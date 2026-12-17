use std::collections::BTreeMap;
use std::marker::PhantomData;

use laravel::db::{self, Builder, Condition};
use laravel::model::Model;
use serde::Serialize;
use serde_json::Value;

use crate::breadcrumb::Crumb;
use crate::field::{Field, FieldType, FilterColumn, strip_tags};
use crate::listing::{RowOptions, RowView};
use crate::permissions::CrudPermissions;
use crate::relation::Relation;

pub(crate) type Scope = Box<dyn Fn(Builder) -> Builder + Send + Sync>;
pub(crate) type RowOptionsFn = Box<dyn Fn(&RowView) -> RowOptions + Send + Sync>;

/// A button the listing shows on every row, such as "Print".
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ExtraButton {
    /// Where the button goes. `{id}` is replaced by the row's key; without it the key is appended.
    pub url: String,
    pub title: String,
    pub icon: String,
    pub class: String,
    pub target: String,
    pub confirm: bool,
    pub confirmmessage: String,
}

impl ExtraButton {
    #[must_use]
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            title: String::new(),
            icon: "fa fa-star".to_owned(),
            class: "default".to_owned(),
            target: String::new(),
            confirm: false,
            confirmmessage: "¿Estas seguro?".to_owned(),
        }
    }

    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    #[must_use]
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = icon.into();
        self
    }

    #[must_use]
    pub fn class(mut self, class: impl Into<String>) -> Self {
        self.class = class.into();
        self
    }

    #[must_use]
    pub fn target(mut self, target: impl Into<String>) -> Self {
        self.target = target.into();
        self
    }

    /// Ask for confirmation, with `message`, before following the link.
    #[must_use]
    pub fn confirm(mut self, message: impl Into<String>) -> Self {
        self.confirm = true;
        self.confirmmessage = message.into();
        self
    }

    /// Ask for confirmation with the default message.
    #[must_use]
    pub const fn confirmed(mut self) -> Self {
        self.confirm = true;
        self
    }
}

/// A link next to the "Add" button.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ExtraAction {
    pub url: String,
    pub title: String,
    pub target: String,
}

impl ExtraAction {
    #[must_use]
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            title: String::new(),
            target: String::new(),
        }
    }

    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    #[must_use]
    pub fn target(mut self, target: impl Into<String>) -> Self {
        self.target = target.into();
        self
    }
}

/// The direction of the listing's default order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    Asc,
    Desc,
}

pub(crate) struct LeftJoin {
    pub table: String,
    pub left: String,
    pub operator: String,
    pub right: String,
}

/// A declarative CRUD screen over the model `M`: its listing, filters, form and validation.
///
/// Build one where the screen's handlers are (a function the handlers call is the usual place,
/// as it runs for every request and may read the request's user), declare its fields and call
/// the action from a handler. See [`handlers!`](crate::handlers).
///
/// `M` supplies the table, the key and the columns: a field that names a column the model does not
/// have is reported when the screen runs, not as a SQL error.
pub struct Crud<M> {
    pub(crate) title: String,
    pub(crate) layout: Option<String>,
    pub(crate) per_page: i64,
    pub(crate) show_search: bool,
    pub(crate) responsive: bool,
    pub(crate) state_save: bool,
    pub(crate) fields: Vec<Field>,
    pub(crate) relations: BTreeMap<String, Relation>,
    pub(crate) hidden: Vec<(String, Value)>,
    pub(crate) ignored: Vec<String>,
    pub(crate) permissions: Option<CrudPermissions>,
    pub(crate) module: Option<String>,
    pub(crate) orders: Vec<(usize, Direction)>,
    pub(crate) extra_buttons: Vec<ExtraButton>,
    pub(crate) extra_actions: Vec<ExtraAction>,
    pub(crate) left_joins: Vec<LeftJoin>,
    pub(crate) wheres: Vec<Condition>,
    pub(crate) scopes: Vec<Scope>,
    pub(crate) row_options: Option<RowOptionsFn>,
    pub(crate) soft_delete: Option<String>,
    pub(crate) breadcrumb: Vec<Crumb>,
    pub(crate) show_breadcrumb: bool,
    model: PhantomData<fn() -> M>,
}

impl<M: Model + Serialize> Default for Crud<M> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M: Model + Serialize> Crud<M> {
    #[must_use]
    pub fn new() -> Self {
        Self {
            title: String::new(),
            layout: None,
            per_page: 50,
            show_search: true,
            responsive: true,
            state_save: true,
            fields: Vec::new(),
            relations: BTreeMap::new(),
            hidden: Vec::new(),
            ignored: vec!["_token".to_owned(), "_method".to_owned(), "__tz__".to_owned()],
            permissions: None,
            module: None,
            orders: Vec::new(),
            extra_buttons: Vec::new(),
            extra_actions: Vec::new(),
            left_joins: Vec::new(),
            wheres: Vec::new(),
            scopes: Vec::new(),
            row_options: None,
            soft_delete: None,
            breadcrumb: Vec::new(),
            show_breadcrumb: true,
            model: PhantomData,
        }
    }

    pub(crate) fn table() -> &'static str {
        M::META.table
    }

    pub(crate) fn key() -> &'static str {
        M::META.key.name()
    }

    /// The listing's title.
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    /// The template the pages extend, such as `layouts.app` (the default, or `CRUD_LAYOUT`).
    #[must_use]
    pub fn layout(mut self, layout: impl Into<String>) -> Self {
        self.layout = Some(layout.into());
        self
    }

    /// Rows per page; `-1` shows them all.
    #[must_use]
    pub const fn per_page(mut self, rows: i64) -> Self {
        self.per_page = rows;
        self
    }

    /// Whether the listing has the column filters.
    #[must_use]
    pub const fn show_search(mut self, show: bool) -> Self {
        self.show_search = show;
        self
    }

    /// Whether the table scrolls sideways inside its card on a narrow screen.
    #[must_use]
    pub const fn responsive(mut self, responsive: bool) -> Self {
        self.responsive = responsive;
        self
    }

    /// Whether the browser remembers the page, order and filters of the listing.
    #[must_use]
    pub const fn state_save(mut self, save: bool) -> Self {
        self.state_save = save;
        self
    }

    /// Declares a column. The order of the calls is the order of the columns and of the form.
    #[must_use]
    pub fn field(mut self, mut field: Field) -> Self {
        let shown = self.fields.iter().filter(|existing| existing.is_shown()).count();
        field.place(shown, Self::key());
        self.fields.push(field);
        self
    }

    /// Declares how `name`, the part of a `name.column` field before the dot, reaches another table.
    #[must_use]
    pub fn relation(mut self, name: impl Into<String>, relation: Relation) -> Self {
        self.relations.insert(name.into(), relation);
        self
    }

    /// `LEFT JOIN table ON left operator right` in the listing, for fields declared with `.foreign(false)`.
    #[must_use]
    pub fn left_join(
        mut self,
        table: impl Into<String>,
        left: impl Into<String>,
        operator: impl Into<String>,
        right: impl Into<String>,
    ) -> Self {
        self.left_joins.push(LeftJoin {
            table: table.into(),
            left: left.into(),
            operator: operator.into(),
            right: right.into(),
        });
        self
    }

    /// A condition every row of the listing meets: `crud.filter(col("active").eq(true))`.
    #[must_use]
    pub fn filter(mut self, condition: Condition) -> Self {
        self.wheres.push(condition);
        self
    }

    /// A raw SQL condition every row of the listing meets. Write only SQL you control.
    #[must_use]
    pub fn filter_raw(mut self, sql: &'static str) -> Self {
        self.wheres.push(db::raw!(db::AssertSqlSafe(sql)).into());
        self
    }

    /// Changes the listing's query after the fixed conditions and before the totals are counted, so
    /// they only count what the scope allows. It does not affect the form, `update` or `destroy`.
    #[must_use]
    pub fn query_scope(mut self, scope: impl Fn(Builder) -> Builder + Send + Sync + 'static) -> Self {
        self.scopes.push(Box::new(scope));
        self
    }

    /// Decides which standard buttons a row shows. It can hide a button, never grant one: the
    /// permissions still decide, and the server must still enforce them.
    #[must_use]
    pub fn row_options(mut self, options: impl Fn(&RowView) -> RowOptions + Send + Sync + 'static) -> Self {
        self.row_options = Some(Box::new(options));
        self
    }

    /// Deletes by setting `column` (a nullable datetime, such as `deleted_at`) to now instead of removing
    /// the row. Rows where it is set no longer appear in the listing and answer `404` to `show`, `edit`
    /// and `update`. Without it `destroy` deletes the row, as before.
    #[must_use]
    pub fn soft_deletes(mut self, column: impl Into<String>) -> Self {
        self.soft_delete = Some(column.into());
        self
    }

    /// The listing's order when the user has not chosen one: the `column`-th shown field.
    #[must_use]
    pub fn order_by(mut self, column: usize, direction: Direction) -> Self {
        self.orders.push((column, direction));
        self
    }

    /// A value saved with every record without being in the form.
    #[must_use]
    pub fn hidden(mut self, field: impl Into<String>, value: impl Into<Value>) -> Self {
        self.hidden.push((field.into(), value.into()));
        self
    }

    /// A key of the request that is never saved (`_token`, `_method` and `__tz__` always are).
    #[must_use]
    pub fn ignore_field(mut self, field: impl Into<String>) -> Self {
        self.ignored.push(field.into());
        self
    }

    /// The permissions the buttons follow, instead of asking [`Permissions`](crate::Permissions).
    #[must_use]
    pub const fn permissions(mut self, permissions: CrudPermissions) -> Self {
        self.permissions = Some(permissions);
        self
    }

    /// The module [`Permissions`](crate::Permissions) is asked about (`catalogs.clients`). By default it is
    /// the path of the handler's module without the configured prefix.
    #[must_use]
    pub fn module(mut self, module: impl Into<String>) -> Self {
        self.module = Some(module.into());
        self
    }

    /// A button on every row.
    #[must_use]
    pub fn extra_button(mut self, button: ExtraButton) -> Self {
        self.extra_buttons.push(button);
        self
    }

    /// A link next to the "Add" button.
    #[must_use]
    pub fn extra_action(mut self, action: ExtraAction) -> Self {
        self.extra_actions.push(action);
        self
    }

    /// A custom breadcrumb trail, instead of the default two items.
    #[must_use]
    pub fn breadcrumb(mut self, trail: impl IntoIterator<Item = Crumb>) -> Self {
        self.breadcrumb = trail.into_iter().collect();
        self
    }

    /// Whether the pages show a breadcrumb at all.
    #[must_use]
    pub const fn show_breadcrumb(mut self, show: bool) -> Self {
        self.show_breadcrumb = show;
        self
    }

    // ---- What the declaration says --------------------------------------------------------

    #[must_use]
    pub fn fields(&self) -> &[Field] {
        &self.fields
    }

    fn names<'a>(fields: impl Iterator<Item = &'a Field>) -> Vec<&'a str> {
        fields.map(Field::field).collect()
    }

    /// The fields the listing shows, in order. The index into this list is what a column filter sends.
    #[must_use]
    pub fn shown(&self) -> Vec<&Field> {
        self.fields.iter().filter(|field| field.is_shown()).collect()
    }

    #[must_use]
    pub fn show_fields(&self) -> Vec<&str> {
        Self::names(self.fields.iter().filter(|field| field.is_shown()))
    }

    /// Shown fields read from the model's own table (or from a joined one, or from an expression).
    #[must_use]
    pub fn local_show_fields(&self) -> Vec<&str> {
        Self::names(self.fields.iter().filter(|field| field.is_shown() && field.is_local()))
    }

    /// Editable fields that are not columns of another table: the form's fields.
    #[must_use]
    pub fn local_edit_fields(&self) -> Vec<&str> {
        Self::names(
            self.fields
                .iter()
                .filter(|field| field.is_editable() && !field.field().contains('.')),
        )
    }

    #[must_use]
    pub fn edit_fields(&self) -> Vec<&str> {
        Self::names(self.fields.iter().filter(|field| field.is_editable()))
    }

    #[must_use]
    pub fn multi_fields(&self) -> Vec<&str> {
        Self::names(self.fields.iter().filter(|field| field.kind() == FieldType::Multi))
    }

    /// The shown fields by relation: `{"country": [["name AS country_name"]]}`.
    #[must_use]
    pub fn foreign_fields(&self) -> BTreeMap<String, Vec<Vec<String>>> {
        let mut grouped: BTreeMap<String, Vec<Vec<String>>> = BTreeMap::new();
        for field in self.fields.iter().filter(|field| field.is_shown()) {
            if let Some((relation, column)) = field.through() {
                grouped
                    .entry(relation.to_owned())
                    .or_default()
                    .push(vec![column.to_owned()]);
            }
        }

        grouped
    }

    /// The shown fields in order, then the key's placeholder: what a column index of an order points at.
    #[must_use]
    pub fn field_order(&self) -> Vec<&str> {
        let mut order = self.show_fields();
        order.push(crate::listing::ID);
        order
    }

    #[must_use]
    pub fn filter_columns(&self) -> Vec<FilterColumn> {
        self.shown()
            .iter()
            .enumerate()
            .map(|(index, field)| FilterColumn {
                index,
                label: strip_tags(field.name()),
                kind: field.kind(),
            })
            .collect()
    }
}

impl<M: Model + Serialize> Crud<M> {
    /// Checks the declaration against the model: every plain column of a local field must exist.
    pub(crate) fn check(&self) -> Result<(), crate::error::CrudError> {
        for field in &self.fields {
            let name = field.field();
            let plain = !name.contains(['.', '(', ' ', '"']);
            let handled = matches!(field.kind(), FieldType::Multi | FieldType::Password) || false;
            if plain && !handled && !M::META.columns.iter().any(|column| column.name == name) {
                return Err(crate::error::CrudError::UnknownColumn {
                    field: name.to_owned(),
                    table: Self::table().to_owned(),
                });
            }
        }

        Ok(())
    }
}
