//! The nine actions of a CRUD: what the handlers call.

use std::collections::BTreeMap;

use laravel::db::{self, Builder, Value as Bind, Values, col};
use laravel::http::{IntoResponse, Json, Redirect, Request, Response};
use laravel::model::Model;
use laravel::validation::InvalidInput;
use laravel::view::view;
use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::breadcrumb::{self, Page};
use crate::config::CrudConfig;
use crate::crud::Crud;
use crate::field::{Field, FieldType};
use crate::labels::Labels;
use crate::listing::{Cells, key_value};
use crate::permissions::{self, CrudPermissions};
use crate::relation::{Relation, RelationKind};
use crate::rules;

/// The media type of the listing's schema, which `CrudIndex.vue` asks the page's own address for.
pub const INDEX_MEDIA_TYPE: &str = "application/vnd.csgt.crud-index+json";

#[derive(Serialize)]
struct IndexPage<'a> {
    title: &'a str,
    layout: String,
    breadcrumb: String,
    columns: Vec<&'a str>,
    #[serde(rename = "filterColumns")]
    filter_columns: Vec<crate::field::FilterColumn>,
    permisos: CrudPermissions,
    orders: Value,
    #[serde(rename = "extraButtons")]
    extra_buttons: &'a [crate::crud::ExtraButton],
    #[serde(rename = "extraActions")]
    extra_actions: &'a [crate::crud::ExtraAction],
    #[serde(rename = "queryParameters")]
    query_parameters: String,
    #[serde(rename = "perPage")]
    per_page: i64,
    #[serde(rename = "showSearch")]
    show_search: bool,
    responsive: bool,
    #[serde(rename = "stateSave")]
    state_save: bool,
    schema_url: String,
    labels: Map<String, Value>,
}

#[derive(Serialize)]
struct EditPage {
    title: String,
    layout: String,
    breadcrumb: String,
    pathstore: String,
    action: String,
    editing: bool,
    columns: Vec<Value>,
    data: Value,
    combos: BTreeMap<String, Vec<(String, String)>>,
    #[serde(rename = "queryParameters")]
    query_parameters: String,
    uses: Value,
    labels: Map<String, Value>,
}

fn query_string(request: &Request) -> String {
    request
        .uri()
        .query()
        .filter(|query| !query.is_empty())
        .map(|query| format!("?{query}"))
        .unwrap_or_default()
}

fn down_level(path: &str) -> String {
    let trimmed = path.trim_end_matches('/');

    trimmed
        .rsplit_once('/')
        .map_or_else(String::new, |(parent, _)| parent.to_owned())
}

fn bind(value: &Value) -> Bind<'static> {
    match value {
        Value::Null => Bind::Text(None),
        Value::String(text) if text.trim().is_empty() => Bind::Text(None),
        Value::String(text) => Bind::Text(Some(text.clone().into())),
        Value::Bool(flag) => Bind::Text(Some(u8::from(*flag).to_string().into())),
        other => Bind::Text(Some(other.to_string().into())),
    }
}

fn truthy(value: &Value) -> bool {
    match value {
        Value::Bool(flag) => *flag,
        Value::Number(number) => number.as_f64().is_some_and(|number| number != 0.0),
        Value::String(text) => !matches!(
            text.trim().to_ascii_lowercase().as_str(),
            "" | "0" | "false" | "off" | "no"
        ),
        _ => false,
    }
}

/// `text`, a local date-time, as UTC for a browser `hours` east of UTC (Carbon's
/// `shiftTimezone($tz)->setTimezone('UTC')`).
fn to_utc(text: &str, hours: f64) -> Option<String> {
    use laravel::time::{Span, civil};

    let text = text.trim();
    let local = text
        .parse::<civil::DateTime>()
        .or_else(|_| text.parse::<civil::Date>().map(|day| day.at(0, 0, 0, 0)))
        .ok()?;
    let shifted = local
        .checked_sub(Span::new().minutes((hours * 60.0).round() as i64))
        .ok()?;

    Some(shifted.strftime("%Y-%m-%d %H:%M:%S").to_string())
}

fn denied() -> laravel::Error {
    laravel::abort_with(403, "This action is not allowed.")
}

impl<M: Model + Serialize> Crud<M> {
    fn labels() -> Labels {
        Labels::new(&laravel::config().section::<CrudConfig>().locale)
    }

    fn layout_name(&self) -> String {
        self.layout
            .clone()
            .unwrap_or_else(|| laravel::config().section::<CrudConfig>().layout.clone())
    }

    fn module_name(&self, request: &Request) -> String {
        if let Some(module) = &self.module {
            return module.clone();
        }
        let prefix = laravel::config().section::<CrudConfig>().handler_prefix.clone();
        let handler = request.current_route().map_or("", |route| route.handler());

        handler
            .strip_prefix(prefix.as_str())
            .and_then(|path| path.rsplit_once("::"))
            .map(|(module, _)| module.replace("::", "."))
            .unwrap_or_default()
    }

    async fn allowed(&self, request: &Request) -> laravel::Result<CrudPermissions> {
        if let Some(fixed) = self.permissions {
            return Ok(fixed);
        }

        permissions::resolve()
            .await?
            .crud(request, &self.module_name(request))
            .await
    }

    fn breadcrumb_html(&self, page: Page, list_url: &str) -> String {
        if !self.show_breadcrumb {
            return String::new();
        }

        breadcrumb::render(&self.breadcrumb, page, list_url, &self.title, &Self::labels())
    }

    // ---- The listing ----------------------------------------------------------------------

    fn order_json(&self) -> Vec<Value> {
        self.orders
            .iter()
            .map(|(column, direction)| json!({ "column": column, "dir": direction }))
            .collect()
    }

    /// `GET /resource`: the page that mounts `CrudIndex.vue`, or its schema as JSON when asked for it.
    ///
    /// # Errors
    ///
    /// Fails when the declaration is wrong or the permissions can't be read.
    pub async fn index(&self, request: &Request) -> laravel::Result<Response> {
        self.check()?;
        let permissions = self.allowed(request).await?;
        let labels = Self::labels();
        let query = request.uri().query().filter(|query| !query.is_empty());
        let suffix = query.map(|query| format!("?{query}")).unwrap_or_default();

        if request
            .acceptable_types()
            .iter()
            .any(|accepted| accepted == INDEX_MEDIA_TYPE)
        {
            let base = request.url();
            let base = base.trim_end_matches('/');
            let columns: Vec<Value> = self
                .shown()
                .iter()
                .enumerate()
                .map(|(index, field)| field.column_schema(index))
                .collect();
            let url = |allowed: bool, path: &str| allowed.then(|| format!("{base}{path}{suffix}"));
            let body = json!({
                "title": self.title,
                "columns": columns,
                "showSearch": self.show_search,
                "stateSave": self.state_save,
                "responsive": self.responsive,
                "perPage": self.per_page,
                "order": self.order_json(),
                "dataUrl": format!("{base}/data{suffix}"),
                "createUrl": url(permissions.create, "/create"),
                "editUrl": url(permissions.update, "/{id}/edit"),
                "deleteUrl": url(permissions.destroy, "/{id}"),
                "extraActions": self.extra_actions,
                "extraButtons": self.extra_buttons,
                "queryString": query,
                "locale": labels.locale(),
                "labels": labels.vue(),
            });
            let headers = [
                ("content-type", INDEX_MEDIA_TYPE),
                ("cache-control", "no-store, private"),
                ("vary", "Accept"),
            ];

            return Ok((headers, body.to_string()).into_response());
        }

        let orders: Value = if self.orders.is_empty() {
            json!([])
        } else {
            Value::Object(
                self.orders
                    .iter()
                    .map(|(column, direction)| (column.to_string(), json!(direction)))
                    .collect(),
            )
        };
        let page = IndexPage {
            title: &self.title,
            layout: self.layout_name(),
            breadcrumb: self.breadcrumb_html(Page::Index, ""),
            columns: self.show_fields(),
            filter_columns: self.filter_columns(),
            permisos: permissions,
            orders,
            extra_buttons: &self.extra_buttons,
            extra_actions: &self.extra_actions,
            query_parameters: suffix.clone(),
            per_page: self.per_page,
            show_search: self.show_search,
            responsive: self.responsive,
            state_save: self.state_save,
            schema_url: format!("{}{suffix}", request.path()),
            labels: labels.vue(),
        };

        Ok(view("csgtcrud::index", page).into_response())
    }

    // ---- Reading one record ---------------------------------------------------------------

    /// The one live record: a soft-deleted row is as good as gone.
    fn record_query(&self, id: &str) -> Builder {
        let query = db::table(Self::table()).filter(col(Self::key()).eq(key_value(id)));
        match &self.soft_delete {
            Some(column) => query.filter(col(column.as_str()).is_null()),
            None => query,
        }
    }

    /// The columns of the model as a JSON object, or `None` when there is no such row.
    async fn record(&self, id: &str) -> laravel::Result<Option<Map<String, Value>>> {
        let mut names: Vec<&str> = vec![Self::key()];
        names.extend(
            M::META
                .columns
                .iter()
                .map(|column| column.name)
                .filter(|name| *name != Self::key()),
        );

        let kinds: Vec<Option<FieldType>> = names
            .iter()
            .map(|name| {
                self.fields
                    .iter()
                    .find(|field| field.column() == *name)
                    .map(Field::kind)
            })
            .collect();

        Ok(self
            .record_query(id)
            .select(names.clone())
            .first::<Cells>()
            .await?
            .map(|cells| names.into_iter().map(str::to_owned).zip(cells.values(&kinds)).collect()))
    }

    /// `GET /resource/{id}` and `GET /resource/{id}/detail`: the record as JSON.
    ///
    /// # Errors
    ///
    /// Answers `404` when there is no such record.
    pub async fn show(&self, request: &Request, id: &str) -> laravel::Result<Response> {
        self.detail(request, id).await
    }

    /// `GET /resource/{id}/detail`: the record as JSON.
    ///
    /// # Errors
    ///
    /// Answers `404` when there is no such record.
    pub async fn detail(&self, _request: &Request, id: &str) -> laravel::Result<Response> {
        let record = self
            .record(id)
            .await?
            .ok_or_else(|| laravel::abort_with(404, "There is no such record."))?;

        Ok(Json(record).into_response())
    }

    // ---- The form -------------------------------------------------------------------------

    async fn combos(&self) -> laravel::Result<BTreeMap<String, Vec<(String, String)>>> {
        let mut combos = BTreeMap::new();
        for field in self
            .fields
            .iter()
            .filter(|field| field.is_editable() && !field.field().contains('.'))
        {
            match (field.kind(), field.many()) {
                (
                    FieldType::Multi,
                    Some(Relation {
                        table,
                        kind:
                            RelationKind::BelongsToMany {
                                owner_key,
                                label_column,
                                ..
                            },
                    }),
                ) => {
                    let rows: Vec<Cells> = db::table(table.as_str())
                        .select([owner_key.as_str(), label_column.as_str()])
                        .order_by(col(owner_key.as_str()).asc())
                        .get()
                        .await?;
                    let options = rows
                        .iter()
                        .map(|cells| cells.values(&[]))
                        .filter_map(|cells| Some((text(cells.first()?), text(cells.get(1)?))))
                        .collect();
                    combos.insert(field.column().to_owned(), options);
                }
                (FieldType::Combobox | FieldType::Enum, _) => {
                    combos.insert(field.column().to_owned(), field.current_options().await?);
                }
                _ => {}
            }
        }

        Ok(combos)
    }

    /// The related keys of a multi field for one record.
    async fn selected(&self, relation: &Relation, id: &str) -> laravel::Result<Vec<Value>> {
        let RelationKind::BelongsToMany {
            pivot,
            pivot_key,
            related_key,
            ..
        } = &relation.kind
        else {
            return Ok(Vec::new());
        };
        let rows: Vec<Cells> = db::table(pivot.as_str())
            .select([related_key.as_str()])
            .filter(col(pivot_key.as_str()).eq(key_value(id)))
            .order_by(col(related_key.as_str()).asc())
            .get()
            .await?;

        Ok(rows.iter().filter_map(|cells| cells.values(&[]).pop()).collect())
    }

    async fn form(&self, request: &Request, id: Option<&str>) -> laravel::Result<Response> {
        self.check()?;
        let permissions = self.allowed(request).await?;
        if !(if id.is_some() {
            permissions.update
        } else {
            permissions.create
        }) {
            return Err(denied());
        }
        let fields: Vec<&Field> = self
            .fields
            .iter()
            .filter(|field| field.is_editable() && !field.field().contains('.'))
            .collect();

        let mut data = Value::Null;
        if let Some(id) = id {
            let mut record = self
                .record(id)
                .await?
                .ok_or_else(|| laravel::abort_with(404, "There is no such record."))?;
            record.retain(|name, _| name == Self::key() || fields.iter().any(|field| field.column() == name));
            for field in fields.iter().filter(|field| field.kind() == FieldType::Multi) {
                if let Some(relation) = field.many() {
                    record.insert(
                        field.column().to_owned(),
                        Value::Array(self.selected(relation, id).await?),
                    );
                }
            }
            data = Value::Object(record);
        }
        // What the user typed before a failed validation wins over what is stored.
        if let Some(record) = data.as_object_mut().or(None) {
            for field in &fields {
                if let Some(old) = request.old::<Value>(field.column()) {
                    record.insert(field.column().to_owned(), old);
                }
            }
        }

        let list = request.path().to_owned();
        let list_url = match id {
            Some(_) => down_level(&down_level(&list)),
            None => down_level(&list),
        };
        let query = query_string(request);
        let uses = json!({
            "selectize": fields.iter().any(|field| matches!(field.kind(), FieldType::Combobox | FieldType::Enum | FieldType::Multi)),
            "summernote": fields.iter().any(|field| field.kind() == FieldType::Summernote),
        });
        let page = EditPage {
            title: self.title.clone(),
            layout: self.layout_name(),
            breadcrumb: self.breadcrumb_html(if id.is_some() { Page::Edit } else { Page::Create }, &list_url),
            pathstore: list_url.clone(),
            action: format!("{list_url}{}{query}", id.map(|id| format!("/{id}")).unwrap_or_default()),
            editing: id.is_some(),
            columns: fields.iter().map(|field| field.form_schema()).collect(),
            data,
            combos: self.combos().await?,
            query_parameters: query,
            uses,
            labels: Self::labels().form(),
        };

        Ok(view("csgtcrud::edit", page).into_response())
    }

    /// `GET /resource/create`: the empty form.
    ///
    /// # Errors
    ///
    /// Answers `403` without the `create` permission.
    pub async fn create(&self, request: &Request) -> laravel::Result<Response> {
        self.form(request, None).await
    }

    /// `GET /resource/{id}/edit`: the form with the record.
    ///
    /// # Errors
    ///
    /// Answers `403` without the `update` permission and `404` when there is no such record.
    pub async fn edit(&self, request: &Request, id: &str) -> laravel::Result<Response> {
        self.form(request, Some(id)).await
    }

    // ---- Saving ---------------------------------------------------------------------------

    /// The values of the declared fields that the request carries, ready to write.
    async fn values(&self, input: &Map<String, Value>, extra: &Map<String, Value>) -> laravel::Result<Values> {
        let hours = input.get("__tz__").and_then(|tz| {
            tz.as_f64()
                .or_else(|| tz.as_str().and_then(|text| text.trim().parse().ok()))
        });
        let mut values = Values::new();

        for field in &self.fields {
            let name = field.column();
            if !field.is_editable()
                || field.is_readonly()
                || field.field().contains('.')
                || !matches!(field.kind(), kind if self.writes(kind))
            {
                continue;
            }
            let Some(value) = input.get(name) else { continue };
            if self.ignored.iter().any(|ignored| ignored == name) {
                continue;
            }

            let bound = match field.kind() {
                FieldType::Password => match value.as_str().map(str::trim) {
                    Some("") | None => continue,
                    Some(plain) => Bind::Text(Some(laravel::hash::make(plain).await?.into_string().into())),
                },
                FieldType::Bool => Bind::Text(Some(u8::from(truthy(value)).to_string().into())),
                FieldType::Datetime if field.utc_enabled() && hours.is_some() => {
                    match value.as_str().and_then(|text| to_utc(text, hours.unwrap_or_default())) {
                        Some(shifted) => Bind::Text(Some(shifted.into())),
                        None => bind(value),
                    }
                }
                _ => bind(value),
            };
            values = values.set(name, bound);
        }
        for (name, value) in extra {
            if self
                .fields
                .iter()
                .any(|field| field.column() == name && field.is_readonly())
            {
                continue;
            }
            if !self
                .fields
                .iter()
                .any(|field| field.column() == name && field.is_editable() && !field.field().contains('.'))
            {
                return Err(crate::error::CrudError::UnknownColumn {
                    field: name.clone(),
                    table: Self::table().to_owned(),
                }
                .into());
            }
            values = values.set(name, bind(value));
        }
        for (name, value) in &self.hidden {
            values = values.set(name, bind(value));
        }

        Ok(values)
    }

    /// Whether a field of this type is written from the request. Files are not (see docs/decisions).
    fn writes(&self, kind: FieldType) -> bool {
        !matches!(
            kind,
            FieldType::Multi | FieldType::File | FieldType::Image | FieldType::Securefile
        )
    }

    fn stamp(values: Values, created: bool) -> Values {
        let now = laravel::now().timestamp().strftime("%Y-%m-%d %H:%M:%S").to_string();
        let mut values = values;
        if created && let Some(stamp) = &M::META.created_at {
            values = values.set(stamp.name, now.clone());
        }
        if let Some(stamp) = &M::META.updated_at {
            values = values.set(stamp.name, now);
        }

        values
    }

    async fn sync(&self, input: &Map<String, Value>, id: &str) -> laravel::Result<()> {
        for field in self
            .fields
            .iter()
            .filter(|field| field.kind() == FieldType::Multi && !field.is_readonly())
        {
            let (
                Some(value),
                Some(Relation {
                    table: _,
                    kind:
                        RelationKind::BelongsToMany {
                            pivot,
                            pivot_key,
                            related_key,
                            ..
                        },
                }),
            ) = (input.get(field.column()), field.many())
            else {
                continue;
            };
            let mut wanted: Vec<String> = match value {
                Value::Array(list) => list.iter().map(text_of).collect(),
                other => vec![text_of(other)],
            };
            wanted.retain(|item| !item.trim().is_empty());
            wanted.sort();
            wanted.dedup();

            db::table(pivot.as_str())
                .filter(col(pivot_key.as_str()).eq(key_value(id)))
                .delete()
                .await?;
            if !wanted.is_empty() {
                let rows: Vec<Values> = wanted
                    .iter()
                    .map(|item| {
                        Values::new()
                            .set(pivot_key, key_value(id))
                            .set(related_key, key_value(item))
                    })
                    .collect();
                db::table(pivot.as_str()).insert(rows).await?;
            }
        }

        Ok(())
    }

    async fn validated(&self, input: &Map<String, Value>, editing: Option<&str>) -> laravel::Result<()> {
        let editable: Vec<Field> = self
            .fields
            .iter()
            .filter(|field| field.is_editable() && !field.is_readonly())
            .cloned()
            .collect();
        let errors = rules::validate(&editable, input, &Self::labels(), editing).await?;
        if errors.is_empty() {
            return Ok(());
        }
        let mut invalid = InvalidInput::new();
        for (field, messages) in errors {
            for message in messages {
                invalid.add(&field, message);
            }
        }

        Err(invalid.into())
    }

    /// `POST /resource`: validates and creates the record.
    ///
    /// # Errors
    ///
    /// Answers `403` without the `create` permission and `422` (or back to the form) when validation fails.
    pub async fn store(&self, request: &Request) -> laravel::Result<Response> {
        self.store_with(request, Map::new()).await
    }

    /// [`store`](Self::store) with `extra` columns written as if the form had sent them.
    ///
    /// This is how uploads are saved: a handler with a typed `#[laravel::input]` struct stores the file
    /// and passes the stored name here (`{"logo": "logos/abc.png"}`). Each key must be a declared field,
    /// whatever its type, and its rules are checked against the value.
    ///
    /// # Errors
    ///
    /// As [`store`](Self::store), and `500` when a key is not a declared field.
    pub async fn store_with(&self, request: &Request, extra: Map<String, Value>) -> laravel::Result<Response> {
        self.check()?;
        if !self.allowed(request).await?.create {
            return Err(denied());
        }
        let mut input: Map<String, Value> = request.parse()?;
        input.extend(extra.clone());
        self.validated(&input, None).await?;

        let values = Self::stamp(self.values(&input, &extra).await?, true);
        let mut written = values_json(&input, self);
        written.extend(extra);
        let id = db::table(Self::table()).insert_get_id(values, Self::key()).await?;
        self.sync(&input, &id.to_string()).await?;

        if request.wants_json() {
            written.insert(Self::key().to_owned(), json!(id));

            return Ok(Json(written).into_response());
        }

        Ok(Redirect::to(format!("{}{}", request.path(), query_string(request))).into_response())
    }

    /// `PUT /resource/{id}`: validates and updates the record.
    ///
    /// # Errors
    ///
    /// Answers `403` without the `update` permission, `404` when there is no such record and `422`
    /// (or back to the form) when validation fails.
    pub async fn update(&self, request: &Request, id: &str) -> laravel::Result<Response> {
        self.update_with(request, id, Map::new()).await
    }

    /// [`update`](Self::update) with `extra` columns, as [`store_with`](Self::store_with).
    ///
    /// # Errors
    ///
    /// As [`update`](Self::update), and `500` when a key is not a declared field.
    pub async fn update_with(
        &self,
        request: &Request,
        id: &str,
        extra: Map<String, Value>,
    ) -> laravel::Result<Response> {
        self.check()?;
        if !self.allowed(request).await?.update {
            return Err(denied());
        }
        let mut input: Map<String, Value> = request.parse()?;
        input.extend(extra.clone());
        self.validated(&input, Some(id)).await?;
        if !self.record_query(id).exists().await? {
            return Err(laravel::abort_with(404, "There is no such record."));
        }

        let values = Self::stamp(self.values(&input, &extra).await?, false);
        self.record_query(id).update(values).await?;
        self.sync(&input, id).await?;

        if request.wants_json() {
            return Ok(Json(self.record(id).await?).into_response());
        }

        Ok(Redirect::to(format!("{}{}", down_level(request.path()), query_string(request))).into_response())
    }

    /// `DELETE /resource/{id}`: deletes the record, flashing the outcome.
    ///
    /// # Errors
    ///
    /// Answers `403` without the `destroy` permission.
    pub async fn destroy(&self, request: &Request, id: &str) -> laravel::Result<Response> {
        self.check()?;
        if !self.allowed(request).await?.destroy {
            return Err(denied());
        }
        let labels = Self::labels();

        let deleted = match &self.soft_delete {
            Some(column) => {
                let now = laravel::now().timestamp().strftime("%Y-%m-%d %H:%M:%S").to_string();
                self.record_query(id)
                    .update(Values::new().set(column.as_str(), now))
                    .await
            }
            None => self.record_query(id).delete().await,
        };
        let (message, kind) = match deleted {
            Ok(_) => (labels.get("registroeliminado"), "warning"),
            Err(error) => {
                laravel::report(error);
                (labels.get("registroelimiandoe"), "danger")
            }
        };
        request.session()?.flash("message", message);
        request.session()?.flash("type", kind);

        if request.wants_json() {
            return Ok(Json("ok").into_response());
        }

        Ok(Redirect::to(down_level(request.path())).into_response())
    }
}

/// What the request wrote, as JSON: the declared fields it carried and the hidden values.
fn values_json<M: Model + Serialize>(input: &Map<String, Value>, crud: &Crud<M>) -> Map<String, Value> {
    let mut written = Map::new();
    for field in crud.fields.iter().filter(|field| {
        field.is_editable() && !field.is_readonly() && !field.field().contains('.') && crud.writes(field.kind())
    }) {
        if field.kind() == FieldType::Password {
            continue;
        }
        if let Some(value) = input.get(field.column()) {
            written.insert(field.column().to_owned(), value.clone());
        }
    }
    for (name, value) in &crud.hidden {
        written.insert(name.clone(), value.clone());
    }

    written
}

fn text(value: &Value) -> String {
    text_of(value)
}

fn text_of(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}
