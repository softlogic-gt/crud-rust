use std::collections::BTreeMap;

use laravel::db::{self, col};
use serde_json::{Map, Value};

use crate::field::Field;
use crate::labels::Labels;

/// A validation rule for a form field. They are the ones PHP's `validationRules` strings most often hold:
/// `required|max:40` is `[Rule::Required, Rule::Max(40.0)]`.
#[derive(Debug, Clone, PartialEq)]
pub enum Rule {
    /// The field is present and not blank.
    Required,
    /// A blank value passes without checking the other rules (the default for fields without `Required`).
    Nullable,
    Email,
    Numeric,
    Integer,
    Boolean,
    Url,
    Date,
    /// At least this value for numbers, this many characters for text.
    Min(f64),
    /// At most this value for numbers, this many characters for text.
    Max(f64),
    In(Vec<String>),
    NotIn(Vec<String>),
    /// The same value as another field of the form.
    Same(String),
    /// No other row of `table` holds the value in `column`. When updating, the edited row is left out
    /// by comparing `key_column` with its key.
    Unique {
        table: String,
        column: String,
        key_column: String,
    },
}

/// The errors of a failed validation, by field, in Laravel's wording.
pub type Errors = BTreeMap<String, Vec<String>>;

pub(crate) async fn validate(
    fields: &[Field],
    input: &Map<String, Value>,
    labels: &Labels,
    editing: Option<&str>,
) -> laravel::Result<Errors> {
    let mut errors = Errors::new();

    for field in fields {
        let rules = field.validation_rules();
        if rules.is_empty() {
            continue;
        }
        let name = field.column();
        let value = input.get(name);
        let blank = is_blank(value);

        if blank {
            if rules.contains(&Rule::Required) {
                errors
                    .entry(name.to_owned())
                    .or_default()
                    .push(labels.rule("required", name, &[]));
            }
            continue;
        }
        let value = value.expect("a value that is not blank is present");

        for rule in rules {
            if let Some(message) = check(rule, field, value, input, labels, editing).await? {
                errors.entry(name.to_owned()).or_default().push(message);
            }
        }
    }

    Ok(errors)
}

fn is_blank(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => true,
        Some(Value::String(text)) => text.trim().is_empty(),
        Some(Value::Array(list)) => list.is_empty(),
        Some(_) => false,
    }
}

fn text_of(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

fn number_of(value: &Value) -> Option<f64> {
    match value {
        Value::Number(number) => number.as_f64(),
        Value::String(text) => {
            let text = text.trim();
            let digits = text.strip_prefix(['-', '+']).unwrap_or(text);
            let valid = !digits.is_empty()
                && digits.chars().all(|c| c.is_ascii_digit() || c == '.')
                && digits.matches('.').count() <= 1
                && digits != ".";
            if valid { text.parse().ok() } else { None }
        }
        _ => None,
    }
}

async fn check(
    rule: &Rule,
    field: &Field,
    value: &Value,
    input: &Map<String, Value>,
    labels: &Labels,
    editing: Option<&str>,
) -> laravel::Result<Option<String>> {
    let name = field.column();
    let text = text_of(value);
    let numeric = field
        .validation_rules()
        .iter()
        .any(|rule| matches!(rule, Rule::Numeric | Rule::Integer));
    let failed = |key: &str, replace: &[(&str, String)]| Ok(Some(labels.rule(key, name, replace)));

    match rule {
        Rule::Required | Rule::Nullable => Ok(None),
        Rule::Email if !is_email(&text) => failed("email", &[]),
        Rule::Numeric if number_of(value).is_none() => failed("numeric", &[]),
        Rule::Integer if !is_integer(&text) => failed("integer", &[]),
        Rule::Boolean if !matches!(text.as_str(), "0" | "1" | "true" | "false") => failed("boolean", &[]),
        Rule::Url if !is_url(&text) => failed("url", &[]),
        Rule::Date if !is_date(&text) => failed("date", &[]),
        Rule::Min(minimum) => {
            let size = size_of(value, numeric);
            if size < *minimum {
                failed(
                    if numeric { "min.numeric" } else { "min.string" },
                    &[("min", number_text(*minimum))],
                )
            } else {
                Ok(None)
            }
        }
        Rule::Max(maximum) => {
            let size = size_of(value, numeric);
            if size > *maximum {
                failed(
                    if numeric { "max.numeric" } else { "max.string" },
                    &[("max", number_text(*maximum))],
                )
            } else {
                Ok(None)
            }
        }
        Rule::In(allowed) if !allowed.contains(&text) => failed("in", &[]),
        Rule::NotIn(forbidden) if forbidden.contains(&text) => failed("in", &[]),
        Rule::Same(other) if input.get(other).map(text_of).as_deref() != Some(text.as_str()) => {
            failed("same", &[("other", other.replace('_', " "))])
        }
        Rule::Unique {
            table,
            column,
            key_column,
        } => {
            let mut query = db::table(table.as_str()).filter(col(column.as_str()).eq(text));
            if let Some(key) = editing {
                query = query.filter(col(key_column.as_str()).ne(crate::listing::key_value(key)));
            }
            if query.exists().await? {
                failed("unique", &[])
            } else {
                Ok(None)
            }
        }
        _ => Ok(None),
    }
}

fn size_of(value: &Value, numeric: bool) -> f64 {
    if numeric {
        return number_of(value).unwrap_or(0.0);
    }

    text_of(value).chars().count() as f64
}

fn number_text(number: f64) -> String {
    if number.fract() == 0.0 {
        format!("{number:.0}")
    } else {
        number.to_string()
    }
}

fn is_integer(text: &str) -> bool {
    let digits = text.strip_prefix(['-', '+']).unwrap_or(text);
    !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit())
}

fn is_email(text: &str) -> bool {
    let Some((local, domain)) = text.split_once('@') else {
        return false;
    };

    !local.is_empty()
        && !text.contains(char::is_whitespace)
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !domain.contains('@')
}

fn is_url(text: &str) -> bool {
    text.split_once("://").is_some_and(|(scheme, rest)| {
        !scheme.is_empty()
            && scheme.chars().all(|c| c.is_ascii_alphabetic())
            && !rest.is_empty()
            && !text.contains(char::is_whitespace)
    })
}

fn is_date(text: &str) -> bool {
    text.parse::<laravel::time::civil::Date>().is_ok() || text.parse::<laravel::time::civil::DateTime>().is_ok()
}
