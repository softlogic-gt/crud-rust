use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use serde::Serialize;
use serde_json::Value;

use crate::relation::Relation;
use crate::rules::Rule;

/// How a field is shown in the listing, edited in the form and written to the database.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FieldType {
    String,
    Multi,
    Numeric,
    Date,
    Datetime,
    Time,
    Bool,
    Combobox,
    Password,
    Enum,
    File,
    Image,
    Textarea,
    Url,
    Summernote,
    Securefile,
}

type OptionsFuture = Pin<Box<dyn Future<Output = laravel::Result<Vec<(String, String)>>> + Send>>;

/// Where a select reads its options from each time the form is built.
#[derive(Clone)]
struct OptionsSource(Arc<dyn Fn() -> OptionsFuture + Send + Sync>);

impl fmt::Debug for OptionsSource {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("OptionsSource")
    }
}

/// One column of a CRUD: how it is read, listed, edited and validated.
///
/// `field` is a column of the model's table (`name`), a column of a declared relation
/// (`country.name AS country_name`), a column of a joined table (`countries.name`, with
/// `.foreign(false)`) or a SQL expression (`CONCAT(first, last) AS full_name`). An expression
/// is part of the declaration, never of a request: write only SQL you control.
#[derive(Debug, Clone, Serialize)]
pub struct Field {
    name: String,
    field: String,
    alias: String,
    column: String,
    #[serde(rename = "type")]
    kind: FieldType,
    show: bool,
    editable: bool,
    default: Value,
    class: String,
    decimals: u32,
    searchable: bool,
    options: Vec<(String, String)>,
    filepath: String,
    filewidth: u32,
    fileheight: u32,
    filedisk: Option<String>,
    target: String,
    foreign: bool,
    utc: bool,
    edit_class: String,
    #[serde(skip)]
    readonly: bool,
    #[serde(skip)]
    lazy: Option<OptionsSource>,
    #[serde(skip)]
    rules: Vec<Rule>,
    #[serde(skip)]
    relation: Option<Relation>,
}

impl Field {
    fn new(field: impl Into<String>, kind: FieldType) -> Self {
        let field = field.into();
        let column = match field.contains(')') {
            true => field.clone(),
            false => field.rsplit('.').next().unwrap_or(&field).to_owned(),
        };

        Self {
            name: label_of(&field),
            alias: field.replace('.', "__"),
            column,
            field,
            kind,
            show: true,
            editable: true,
            default: Value::String(String::new()),
            class: String::new(),
            decimals: 0,
            searchable: true,
            options: Vec::new(),
            filepath: String::new(),
            filewidth: 80,
            fileheight: 80,
            filedisk: None,
            target: "_blank".to_owned(),
            foreign: true,
            utc: true,
            edit_class: "col-sm-12".to_owned(),
            readonly: false,
            lazy: None,
            rules: Vec::new(),
            relation: None,
        }
    }

    pub fn text(field: impl Into<String>) -> Self {
        Self::new(field, FieldType::String)
    }

    pub fn numeric(field: impl Into<String>) -> Self {
        Self::new(field, FieldType::Numeric)
    }

    pub fn date(field: impl Into<String>) -> Self {
        Self::new(field, FieldType::Date)
    }

    pub fn datetime(field: impl Into<String>) -> Self {
        Self::new(field, FieldType::Datetime)
    }

    pub fn time(field: impl Into<String>) -> Self {
        Self::new(field, FieldType::Time)
    }

    pub fn boolean(field: impl Into<String>) -> Self {
        Self::new(field, FieldType::Bool)
    }

    pub fn password(field: impl Into<String>) -> Self {
        Self::new(field, FieldType::Password)
    }

    pub fn textarea(field: impl Into<String>) -> Self {
        Self::new(field, FieldType::Textarea)
    }

    pub fn url(field: impl Into<String>) -> Self {
        Self::new(field, FieldType::Url)
    }

    pub fn summernote(field: impl Into<String>) -> Self {
        Self::new(field, FieldType::Summernote)
    }

    /// A select over `options` (value, label) that only shows in the form, like PHP's `combobox`.
    pub fn combobox<K: ToString, L: Into<String>>(
        field: impl Into<String>,
        options: impl IntoIterator<Item = (K, L)>,
    ) -> Self {
        let mut combobox = Self::new(field, FieldType::Combobox).with_options(options);
        combobox.show = false;
        combobox
    }

    /// A [`combobox`](Self::combobox) whose options come from `source`, which runs every time the form is
    /// built, so they are as fresh as the database:
    ///
    /// ```ignore
    /// Field::combobox_with("country_id", || async {
    ///     let rows = query!("SELECT id, name FROM countries ORDER BY name")
    ///         .select_as::<(u64, String)>()
    ///         .await?;
    ///     Ok(rows.into_iter().map(|(id, name)| (id.to_string(), name)).collect())
    /// })
    /// ```
    pub fn combobox_with<F, Fut>(field: impl Into<String>, source: F) -> Self
    where
        F: Fn() -> Fut + Send + Sync + 'static,
        Fut: Future<Output = laravel::Result<Vec<(String, String)>>> + Send + 'static,
    {
        let mut combobox = Self::combobox(field, Vec::<(String, String)>::new());
        combobox.lazy = Some(OptionsSource(Arc::new(move || Box::pin(source()))));
        combobox
    }

    /// An [`enumeration`](Self::enumeration) whose options come from `source`, as in [`combobox_with`](Self::combobox_with).
    pub fn enumeration_with<F, Fut>(field: impl Into<String>, source: F) -> Self
    where
        F: Fn() -> Fut + Send + Sync + 'static,
        Fut: Future<Output = laravel::Result<Vec<(String, String)>>> + Send + 'static,
    {
        let mut enumeration = Self::enumeration(field, Vec::<(String, String)>::new());
        enumeration.lazy = Some(OptionsSource(Arc::new(move || Box::pin(source()))));
        enumeration
    }

    /// A select over `options` (value, label) that shows in the listing too.
    pub fn enumeration<K: ToString, L: Into<String>>(
        field: impl Into<String>,
        options: impl IntoIterator<Item = (K, L)>,
    ) -> Self {
        Self::new(field, FieldType::Enum).with_options(options)
    }

    /// Many records of another table, through a pivot table. `field` names the relation.
    pub fn multi(field: impl Into<String>, relation: Relation) -> Self {
        let mut multi = Self::new(field, FieldType::Multi);
        multi.relation = Some(relation);
        multi
    }

    /// A file saved under the public directory `path`.
    pub fn file(field: impl Into<String>, path: impl Into<String>) -> Self {
        Self::stored(field, FieldType::File, path)
    }

    /// An image saved under the public directory `path`.
    pub fn image(field: impl Into<String>, path: impl Into<String>) -> Self {
        Self::stored(field, FieldType::Image, path)
    }

    /// A file saved in `path` of the filesystem disk `disk`, and served through temporary URLs.
    pub fn secure_file(field: impl Into<String>, path: impl Into<String>, disk: impl Into<String>) -> Self {
        let mut file = Self::stored(field, FieldType::Securefile, path);
        file.filedisk = Some(disk.into());
        file
    }

    fn stored(field: impl Into<String>, kind: FieldType, path: impl Into<String>) -> Self {
        let mut file = Self::new(field, kind);
        file.filepath = path.into();
        file
    }

    fn with_options<K: ToString, L: Into<String>>(mut self, options: impl IntoIterator<Item = (K, L)>) -> Self {
        self.options = options
            .into_iter()
            .map(|(key, label)| (key.to_string(), label.into()))
            .collect();
        self
    }

    /// Shows the field in the form (disabled) and in the listing, but never writes it: `store` and
    /// `update` ignore whatever the request sends for it. For columns the database or a trigger owns.
    #[must_use]
    pub const fn readonly(mut self) -> Self {
        self.readonly = true;
        self
    }

    /// The column header and form label. Defaults to the field with `_` as spaces and a capital.
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.name = label.into();
        self
    }

    #[must_use]
    pub const fn editable(mut self, editable: bool) -> Self {
        self.editable = editable;
        self
    }

    #[must_use]
    pub const fn show(mut self, show: bool) -> Self {
        self.show = show;
        self
    }

    /// CSS classes of the listing's cells.
    #[must_use]
    pub fn class(mut self, class: impl Into<String>) -> Self {
        self.class = class.into();
        self
    }

    /// What the create form starts with.
    #[must_use]
    pub fn default_value(mut self, value: impl Into<Value>) -> Self {
        self.default = value.into();
        self
    }

    /// Decimals the listing shows a numeric field with.
    #[must_use]
    pub const fn decimals(mut self, decimals: u32) -> Self {
        self.decimals = decimals;
        self
    }

    #[must_use]
    pub const fn width(mut self, pixels: u32) -> Self {
        self.filewidth = pixels;
        self
    }

    #[must_use]
    pub const fn height(mut self, pixels: u32) -> Self {
        self.fileheight = pixels;
        self
    }

    /// The `target` of the link a file or URL field renders.
    #[must_use]
    pub fn target(mut self, target: impl Into<String>) -> Self {
        self.target = target.into();
        self
    }

    /// Whether a `relation.column` field is read through the declared relation. Turn it off for a
    /// column of a table added with `left_join`.
    #[must_use]
    pub const fn foreign(mut self, foreign: bool) -> Self {
        self.foreign = foreign;
        self
    }

    /// Whether a date or datetime is stored in UTC, shifted from the browser's time zone.
    #[must_use]
    pub const fn utc(mut self, utc: bool) -> Self {
        self.utc = utc;
        self
    }

    /// The Bootstrap column class of the form group.
    #[must_use]
    pub fn edit_class(mut self, class: impl Into<String>) -> Self {
        self.edit_class = class.into();
        self
    }

    /// Validation rules for the form.
    #[must_use]
    pub fn rules(mut self, rules: impl IntoIterator<Item = Rule>) -> Self {
        self.rules = rules.into_iter().collect();
        self
    }

    pub(crate) fn place(&mut self, shown_before: usize, key_column: &str) {
        if self.field.contains(')') {
            self.alias = format!("a{shown_before}");
        }
        if self.field == key_column {
            self.alias = format!("idsinenc{shown_before}");
            self.editable = false;
        }
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub fn field(&self) -> &str {
        &self.field
    }

    #[must_use]
    pub fn alias(&self) -> &str {
        &self.alias
    }

    /// The field without its relation: `name AS country_name` for `country.name AS country_name`.
    #[must_use]
    pub fn column(&self) -> &str {
        &self.column
    }

    #[must_use]
    pub const fn kind(&self) -> FieldType {
        self.kind
    }

    #[must_use]
    pub const fn is_shown(&self) -> bool {
        self.show
    }

    #[must_use]
    pub const fn is_editable(&self) -> bool {
        self.editable
    }

    #[must_use]
    pub const fn is_readonly(&self) -> bool {
        self.readonly
    }

    #[must_use]
    pub const fn is_foreign(&self) -> bool {
        self.foreign
    }

    #[must_use]
    pub const fn utc_enabled(&self) -> bool {
        self.utc
    }

    #[must_use]
    pub fn options(&self) -> &[(String, String)] {
        &self.options
    }

    #[must_use]
    pub fn default(&self) -> &Value {
        &self.default
    }

    #[must_use]
    pub fn file_path(&self) -> &str {
        &self.filepath
    }

    #[must_use]
    pub fn disk(&self) -> Option<&str> {
        self.filedisk.as_deref()
    }

    #[must_use]
    pub fn validation_rules(&self) -> &[Rule] {
        &self.rules
    }

    #[must_use]
    pub const fn many(&self) -> Option<&Relation> {
        self.relation.as_ref()
    }

    /// The options of a select: the fixed ones, or what the lazy source returns now.
    pub(crate) async fn current_options(&self) -> laravel::Result<Vec<(String, String)>> {
        match &self.lazy {
            Some(source) => (source.0)().await,
            None => Ok(self.options.clone()),
        }
    }

    /// The relation and column of a `relation.column` field read through a declared relation.
    pub(crate) fn through(&self) -> Option<(&str, &str)> {
        if !self.foreign || self.field.contains('"') {
            return None;
        }
        self.field.split_once('.')
    }

    /// Whether the field is read from the model's own table when listing.
    pub(crate) fn is_local(&self) -> bool {
        self.kind != FieldType::Multi && (!self.field.contains('.') || self.field.contains('"') || !self.foreign)
    }

    /// The field without ` AS alias`, for a `WHERE` or `ORDER BY`.
    pub(crate) fn expression(&self) -> &str {
        strip_alias(&self.field)
    }

    /// The name a selected value goes by: the alias, or the column.
    pub(crate) fn output_name(&self) -> &str {
        output_name(&self.field)
    }
}

pub(crate) fn strip_alias(field: &str) -> &str {
    let field = field.trim();
    match field.to_ascii_lowercase().find(" as ") {
        Some(position) => field[..position].trim(),
        None => field,
    }
}

/// The name a column is read by after `SELECT`: the alias when there is one, else the part after the last dot.
pub(crate) fn output_name(field: &str) -> &str {
    let field = field.trim();
    match field.to_ascii_lowercase().rfind(" as ") {
        Some(position) => field[position + 4..].trim(),
        None => field.rsplit('.').next().unwrap_or(field),
    }
}

fn label_of(field: &str) -> String {
    let mut chars = field.chars();
    let capitalised = chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect::<String>())
        .unwrap_or_default();

    capitalised.replace('_', " ")
}

/// A column of the listing's filter form.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct FilterColumn {
    pub index: usize,
    pub label: String,
    #[serde(rename = "type")]
    pub kind: FieldType,
}

pub(crate) fn strip_tags(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    let mut inside = false;
    for character in text.chars() {
        match character {
            '<' => inside = true,
            '>' if inside => inside = false,
            _ if !inside => plain.push(character),
            _ => {}
        }
    }

    plain
}

impl Field {
    /// The column as `CrudIndex.vue` reads it from the schema.
    pub(crate) fn column_schema(&self, index: usize) -> Value {
        serde_json::json!({
            "index": index,
            "label": self.name,
            "type": self.kind,
            "class": self.class,
            "decimals": self.decimals,
            "filepath": self.filepath,
            "filewidth": self.filewidth,
            "target": self.target,
            "utc": self.utc,
        })
    }

    /// The field as the form's component reads it.
    pub(crate) fn form_schema(&self) -> Value {
        serde_json::json!({
            "name": self.name,
            "field": self.column,
            "type": self.kind,
            "default": self.default,
            "class": self.edit_class,
            "decimals": self.decimals,
            "readonly": self.readonly,
            "options": self.options,
            "filepath": self.filepath,
            "utc": self.utc,
        })
    }
}
