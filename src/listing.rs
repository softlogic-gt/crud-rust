//! The listing: the query behind `POST /resource/data` and the JSON `CrudIndex.vue` reads.

use laravel::db::{self, AssertSqlSafe, Builder, Condition, Expr, FromRow, Row, Selection, Value as Bind, col};
use laravel::http::{IntoResponse, Json, Request, Response};
use laravel::model::Model;
use laravel::numeric::Decimal;
use laravel::time::civil;
use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::crud::Crud;
use crate::error::CrudError;
use crate::field::{Field, FieldType, strip_alias};
use crate::relation::{Relation, RelationKind};

/// What a column index of the order stands for when it points at the key.
pub(crate) const ID: &str = "___id___";

/// The buttons a row shows besides the ones its permissions allow; `None` leaves the default.
#[derive(Debug, Clone, Copy, Default, Serialize, PartialEq, Eq)]
pub struct RowOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    update: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    destroy: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    view: Option<bool>,
}

impl RowOptions {
    /// `false` hides the edit button.
    #[must_use]
    pub const fn update(mut self, show: bool) -> Self {
        self.update = Some(show);
        self
    }

    /// `false` hides the delete button.
    #[must_use]
    pub const fn destroy(mut self, show: bool) -> Self {
        self.destroy = Some(show);
        self
    }

    /// `true` shows the edit button as a view button.
    #[must_use]
    pub const fn view(mut self, view: bool) -> Self {
        self.view = Some(view);
        self
    }
}

/// A row of the listing, for [`Crud::row_options`]: its key and the shown columns, by output name
/// (`country_name` for `country.name AS country_name`, `name` for `name`).
#[derive(Debug, Clone)]
pub struct RowView {
    id: Value,
    cells: Vec<(String, Value)>,
}

impl RowView {
    #[must_use]
    pub const fn id(&self) -> &Value {
        &self.id
    }

    #[must_use]
    pub fn get(&self, name: &str) -> Option<&Value> {
        self.cells.iter().find(|(cell, _)| cell == name).map(|(_, value)| value)
    }

    /// Whether the column holds a true value (`1`, `true`, `"1"`).
    #[must_use]
    pub fn is_true(&self, name: &str) -> bool {
        match self.get(name) {
            Some(Value::Bool(flag)) => *flag,
            Some(Value::Number(number)) => number.as_f64().is_some_and(|number| number != 0.0),
            Some(Value::String(text)) => !text.is_empty() && text != "0",
            _ => false,
        }
    }
}

/// Everything a column of a row decodes as. The driver decodes by value, so an integral `DECIMAL`
/// also reads as an integer; the declared type of the field settles which reading is the right one.
#[derive(Default)]
pub(crate) struct Raw {
    text: Option<String>,
    int: Option<i64>,
    decimal: Option<Decimal>,
    date: Option<civil::Date>,
    datetime: Option<civil::DateTime>,
    time: Option<civil::Time>,
}

impl Raw {
    fn decimal_value(&self) -> Option<Value> {
        let decimal = self.decimal.as_ref()?;
        let text = decimal.to_string();

        Some(if text.contains('.') {
            Value::String(text)
        } else {
            text.parse::<i64>().map_or(Value::String(text), Value::from)
        })
    }

    fn datetime_value(&self) -> Option<Value> {
        self.datetime
            .map(|moment| Value::String(moment.strftime("%Y-%m-%d %H:%M:%S").to_string()))
    }

    fn date_value(&self) -> Option<Value> {
        self.date.map(|day| Value::String(day.to_string()))
    }

    fn time_value(&self) -> Option<Value> {
        self.time
            .map(|time| Value::String(time.strftime("%H:%M:%S").to_string()))
    }

    /// The value PDO would give: text as text, integers as integers, decimals and dates as strings.
    fn render(&self, kind: Option<FieldType>) -> Value {
        let hinted = match kind {
            Some(FieldType::Numeric) => self.decimal_value().or_else(|| self.int.map(Value::from)),
            Some(FieldType::Date) => self.date_value(),
            Some(FieldType::Datetime) => self.datetime_value(),
            Some(FieldType::Time) => self.time_value(),
            _ => None,
        };
        if let Some(value) = hinted {
            return value;
        }
        if let Some(text) = &self.text {
            return Value::String(text.clone());
        }
        if let Some(value) = self.int {
            return Value::from(value);
        }
        if let Some(value) = self.decimal_value() {
            return value;
        }
        match self.datetime {
            Some(moment) if moment.time() != civil::Time::midnight() => self.datetime_value(),
            _ => self.date_value().or_else(|| self.datetime_value()),
        }
        .or_else(|| self.time_value())
        .unwrap_or(Value::Null)
    }
}

/// A row read without knowing its columns.
pub(crate) struct Cells(pub Vec<Raw>);

impl Cells {
    /// The values, each read as its position in `kinds` says (and generically past its end).
    pub(crate) fn values(&self, kinds: &[Option<FieldType>]) -> Vec<Value> {
        self.0
            .iter()
            .enumerate()
            .map(|(index, raw)| raw.render(kinds.get(index).copied().flatten()))
            .collect()
    }
}

impl FromRow for Cells {
    fn from_row(row: &Row) -> laravel::Result<Self> {
        Ok(Self(
            (0..row.len())
                .map(|index| Raw {
                    text: row.try_get::<Option<String>>(index).ok().flatten(),
                    int: row.try_get::<Option<i64>>(index).ok().flatten(),
                    decimal: row.try_get::<Option<Decimal>>(index).ok().flatten(),
                    date: row.try_get::<Option<civil::Date>>(index).ok().flatten(),
                    datetime: row.try_get::<Option<civil::DateTime>>(index).ok().flatten(),
                    time: row.try_get::<Option<civil::Time>>(index).ok().flatten(),
                })
                .collect(),
        ))
    }
}

/// A key as the database should compare it: digits are a number, anything else is text.
pub(crate) fn key_value(key: &str) -> Bind<'static> {
    key.parse::<i64>().map_or_else(
        |_| Bind::Text(Some(key.to_owned().into())),
        |number| Bind::BigInteger(Some(number)),
    )
}

fn is_expression(sql: &str) -> bool {
    sql.contains('(') || sql.contains(')') || sql.contains(' ')
}

fn raw(sql: &str) -> Expr {
    db::raw!(AssertSqlSafe(sql.to_owned())).into()
}

/// A column or expression of a declaration as something to select, filter or order by.
fn expression(sql: &str) -> Expr {
    if is_expression(sql) { raw(sql) } else { col(sql) }
}

fn input_number(value: Option<&Value>) -> i64 {
    match value {
        Some(Value::Number(number)) => number.as_i64().unwrap_or(0),
        Some(Value::String(text)) => text.trim().parse().unwrap_or(0),
        _ => 0,
    }
}

impl<M: Model + Serialize> Crud<M> {
    fn key_expr() -> Expr {
        col(format!("{}.{}", Self::table(), Self::key()))
    }

    /// The related table's side of the correlation: `countries.id = clients.country_id`.
    fn correlation(&self, name: &str, relation: &Relation) -> Option<Condition> {
        let table = Self::table();
        Some(match &relation.kind {
            RelationKind::BelongsTo { foreign_key, owner_key } => {
                col(format!("{}.{owner_key}", relation.table)).eq(col(format!("{table}.{foreign_key}")))
            }
            RelationKind::HasOne { foreign_key, local_key } => {
                col(format!("{}.{foreign_key}", relation.table)).eq(col(format!("{table}.{local_key}")))
            }
            RelationKind::BelongsToMany { .. } => {
                return {
                    let _ = name;
                    None
                };
            }
        })
    }

    /// `(SELECT column FROM related WHERE related key = model key LIMIT 1)`.
    fn related_value(&self, name: &str, column: &str) -> Result<Builder, CrudError> {
        let relation = self
            .relations
            .get(name)
            .ok_or_else(|| CrudError::UndeclaredRelation(name.to_owned()))?;
        let correlation = self
            .correlation(name, relation)
            .ok_or_else(|| CrudError::UndeclaredRelation(name.to_owned()))?;

        Ok(db::table(relation.table.as_str())
            .select([Selection::from(expression(strip_alias(column)))])
            .filter(correlation)
            .limit(1))
    }

    /// The condition for a column filter: the value (already wrapped in `%`) like the field.
    fn column_condition(&self, field: &Field, pattern: &str) -> Result<Condition, CrudError> {
        if field.kind() == FieldType::Multi {
            let relation = field
                .many()
                .ok_or_else(|| CrudError::UndeclaredRelation(field.field().to_owned()))?;
            return Ok(db::exists(self.pivot_query(
                relation,
                col(format!("{}.{}", relation.table, label_column(relation))).like(pattern),
            )));
        }
        if let Some((name, column)) = field.through()
            && let Some(relation) = self.relations.get(name)
            && let Some(correlation) = self.correlation(name, relation)
        {
            let related = db::table(relation.table.as_str())
                .filter(correlation)
                .filter(expression(strip_alias(column)).like(pattern));
            return Ok(db::exists(related));
        }

        Ok(expression(field.expression()).like(pattern))
    }

    /// The pivot rows of the model's row that meet `condition` on the related table.
    fn pivot_query(&self, relation: &Relation, condition: Condition) -> Builder {
        let RelationKind::BelongsToMany {
            pivot,
            pivot_key,
            related_key,
            owner_key,
            ..
        } = &relation.kind
        else {
            unreachable!("a multi field holds a belongs-to-many relation");
        };

        db::table(relation.table.as_str())
            .join(
                pivot.as_str(),
                col(format!("{}.{owner_key}", relation.table)).eq(col(format!("{pivot}.{related_key}"))),
            )
            .filter(col(format!("{pivot}.{pivot_key}")).eq(col(format!("{}.{}", Self::table(), Self::key()))))
            .filter(condition)
    }

    /// The listing's query without paging: the select list, joins and fixed conditions.
    fn listing_query(&self) -> Result<Builder, CrudError> {
        let table = Self::table();
        let mut selections: Vec<Selection> = Vec::new();

        for field in self
            .fields
            .iter()
            .filter(|field| field.is_shown() && field.kind() != FieldType::Multi)
        {
            if let Some((name, column)) = field.through()
                && self.relations.contains_key(name)
            {
                selections.push(self.related_value(name, column)?.alias(field.output_name()));
            } else {
                selections.push(db::raw!(AssertSqlSafe(field.field().to_owned())).into());
            }
        }
        selections.push(db::raw!(AssertSqlSafe(format!("{table}.{} AS {ID}", Self::key()))).into());

        let mut query = db::table(table).select(selections);
        for join in &self.left_joins {
            query = query.left_join(join.table.as_str(), join_condition(join));
        }
        if let Some(column) = &self.soft_delete {
            query = query.filter(col(format!("{table}.{column}")).is_null());
        }
        for condition in &self.wheres {
            query = query.filter(condition.clone());
        }
        for scope in &self.scopes {
            query = scope(query);
        }

        Ok(query)
    }

    fn apply_filters(&self, mut query: Builder, filters: Option<&Value>) -> Result<(Builder, bool), CrudError> {
        let Some(Value::Array(filters)) = filters else {
            return Ok((query, false));
        };
        let shown = self.shown();
        let mut applied = false;

        for filter in filters {
            let Some(filter) = filter.as_object() else { continue };
            let Some(index) = filter.get("column").and_then(column_index) else {
                continue;
            };
            let value = match filter.get("value") {
                Some(Value::String(text)) => text.trim().to_owned(),
                Some(Value::Number(number)) => number.to_string(),
                Some(Value::Bool(flag)) => u8::from(*flag).to_string(),
                _ => String::new(),
            };
            let Some(field) = shown.get(index) else { continue };
            if value.is_empty() {
                continue;
            }

            query = query.filter(self.column_condition(field, &format!("%{value}%"))?);
            applied = true;
        }

        Ok((query, applied))
    }

    fn apply_order(&self, mut query: Builder, orders: Option<&Value>) -> Result<Builder, CrudError> {
        let Some(Value::Array(orders)) = orders else {
            return Ok(query.order_by(Self::key_expr().asc()));
        };
        let order_fields = self.field_order();

        for order in orders {
            let Some(column) = order.get("column").and_then(column_index) else {
                continue;
            };
            let Some(name) = order_fields.get(column) else { continue };
            let descending = order
                .get("dir")
                .and_then(Value::as_str)
                .is_some_and(|dir| dir.eq_ignore_ascii_case("desc"));

            if *name == ID {
                let key = Self::key_expr();
                query = query.order_by(if descending { key.desc() } else { key.asc() });
                continue;
            }
            let Some(field) = self.shown().get(column).copied() else {
                continue;
            };
            if field.kind() == FieldType::Multi {
                continue;
            }
            query = self.order_field(query, field, descending)?;
        }

        Ok(query.order_by(Self::key_expr().asc()))
    }

    fn order_field(&self, query: Builder, field: &Field, descending: bool) -> Result<Builder, CrudError> {
        let sql = field.expression();
        let related = sql.contains('.') && !sql.contains('"') && !sql.contains('(');

        let order = if related
            && let Some((name, column)) = sql.split_once('.')
            && self.relations.contains_key(name)
        {
            let value = self.related_value(name, column)?;
            if descending { value.desc() } else { value.asc() }
        } else {
            let expr = expression(sql);
            if descending { expr.desc() } else { expr.asc() }
        };

        Ok(query.order_by(order))
    }

    /// The related labels of each multi field, by the key of the model's row, joined as PHP does.
    async fn multi_labels(&self, ids: &[Value]) -> laravel::Result<Vec<std::collections::HashMap<String, String>>> {
        let mut loaded = Vec::new();
        for field in self
            .fields
            .iter()
            .filter(|field| field.is_shown() && field.kind() == FieldType::Multi)
        {
            let mut labels: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();
            if let Some(Relation {
                kind:
                    RelationKind::BelongsToMany {
                        pivot,
                        pivot_key,
                        related_key,
                        owner_key,
                        label_column,
                    },
                table,
            }) = field.many()
            {
                let rows: Vec<Cells> = db::table(table.as_str())
                    .join(
                        pivot.as_str(),
                        col(format!("{table}.{owner_key}")).eq(col(format!("{pivot}.{related_key}"))),
                    )
                    .select([
                        col(format!("{pivot}.{pivot_key}")),
                        col(format!("{table}.{label_column}")),
                    ])
                    .filter(col(format!("{pivot}.{pivot_key}")).is_in(ids.iter().map(value_bind).collect::<Vec<_>>()))
                    .order_by(col(format!("{table}.{owner_key}")).asc())
                    .get()
                    .await?;
                for cells in rows.iter().map(|cells| cells.values(&[])) {
                    if let [owner, Value::String(label)] = cells.as_slice()
                        && !label.is_empty()
                    {
                        labels.entry(owner.to_string()).or_default().push(label.clone());
                    }
                }
            }
            loaded.push(
                labels
                    .into_iter()
                    .map(|(owner, labels)| (owner, labels.join(", ")))
                    .collect(),
            );
        }

        Ok(loaded)
    }

    /// `POST /resource/data`: one page of the listing as `{draw, recordsTotal, recordsFiltered, data}`.
    ///
    /// # Errors
    ///
    /// Fails when the declaration is wrong ([`CrudError`]) or the database can't be queried.
    pub async fn data(&self, request: &Request) -> laravel::Result<Response> {
        self.check()?;
        let input: Map<String, Value> = request.parse()?;
        let base = self.listing_query().map_err(laravel::Error::from)?;

        let total = base.count().await?;
        let (filtered_query, filtered) = self
            .apply_filters(base, input.get("filters"))
            .map_err(laravel::Error::from)?;
        let matching = if filtered { filtered_query.count().await? } else { total };

        let start = input_number(input.get("start")).max(0).unsigned_abs();
        let length = input_number(input.get("length"));
        let mut page = self
            .apply_order(filtered_query, input.get("order"))
            .map_err(laravel::Error::from)?
            .offset(start);
        if length >= 0 {
            page = page.limit(length.unsigned_abs());
        }
        let rows: Vec<Cells> = page.get().await?;

        let kinds: Vec<Option<FieldType>> = self
            .shown()
            .iter()
            .filter(|field| field.kind() != FieldType::Multi)
            .map(|field| Some(field.kind()))
            .collect();
        let rows: Vec<Vec<Value>> = rows.iter().map(|cells| cells.values(&kinds)).collect();
        let ids: Vec<Value> = rows.iter().filter_map(|cells| cells.last().cloned()).collect();
        let multi = self.multi_labels(&ids).await?;
        let shown = self.shown();

        let mut data = Vec::with_capacity(rows.len());
        for cells in rows {
            let id = cells.last().cloned().unwrap_or(Value::Null);
            let mut local = cells.into_iter();
            let mut multi_index = 0;
            let mut object = Map::new();
            let mut named = Vec::new();

            for (index, field) in shown.iter().enumerate() {
                let value = if field.kind() == FieldType::Multi {
                    let joined = multi[multi_index].get(&id.to_string()).cloned().unwrap_or_default();
                    multi_index += 1;
                    Value::String(joined)
                } else {
                    local.next().unwrap_or(Value::Null)
                };
                named.push((field.output_name().to_owned(), value.clone()));
                object.insert(index.to_string(), value);
            }
            object.insert("DT_RowId".to_owned(), id.clone());
            if let Some(options) = &self.row_options {
                object.insert(
                    "DT_RowOptions".to_owned(),
                    json!(options(&RowView { id, cells: named })),
                );
            }
            data.push(Value::Object(object));
        }

        let body = json!({
            "draw": input.get("draw").cloned().unwrap_or(Value::Null),
            "recordsTotal": total,
            "recordsFiltered": matching,
            "data": data,
        });

        Ok(Json(body).into_response())
    }
}

fn value_bind(value: &Value) -> Bind<'static> {
    match value {
        Value::Number(number) => number.as_i64().map_or_else(
            || Bind::Text(Some(number.to_string().into())),
            |n| Bind::BigInteger(Some(n)),
        ),
        other => Bind::Text(Some(other.as_str().unwrap_or_default().to_owned().into())),
    }
}

fn column_index(value: &Value) -> Option<usize> {
    match value {
        Value::Number(number) => number.as_u64().and_then(|index| usize::try_from(index).ok()),
        Value::String(text) => text.trim().parse().ok(),
        _ => None,
    }
}

fn label_column(relation: &Relation) -> &str {
    match &relation.kind {
        RelationKind::BelongsToMany { label_column, .. } => label_column,
        _ => "id",
    }
}

fn join_condition(join: &crate::crud::LeftJoin) -> Condition {
    let left = col(join.left.as_str());
    let right = col(join.right.as_str());

    match join.operator.as_str() {
        "<>" | "!=" => left.ne(right),
        "<" => left.lt(right),
        "<=" => left.le(right),
        ">" => left.gt(right),
        ">=" => left.ge(right),
        _ => left.eq(right),
    }
}
