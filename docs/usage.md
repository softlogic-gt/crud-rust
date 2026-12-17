# Using csgt-crud

A CRUD screen is a function that builds a `Crud<Model>` and a module of handlers made from it.

## Install

```toml
[dependencies]
csgt-crud = { git = "https://github.com/softlogic-gt/crud-rust", tag = "v0.3.0" }
```

Add the provider (`providers.add(csgt_crud::CrudServiceProvider)`), set `CRUD_LOCALE=es` for Spanish pages and messages, and run `crud:publish` once. Register the components in `resources/js/app.js` (`axios` and `@fortawesome/fontawesome-svg-core` must be in your `package.json`):

```js
import CrudIndex from './vendor/csgt-crud/CrudIndex.vue';
import CrudForm from './vendor/csgt-crud/CrudForm.vue';

app.component('crud-index', CrudIndex);
app.component('crud-form', CrudForm);
```

The pages extend the template named by `CRUD_LAYOUT` (default `layouts.app`, with the blocks `title`, `page_title`, `breadcrumb` and `content`, as the app-template has).

## A screen

```
cargo run -- make:crud catalogs/clients --model Client
```

writes `src/http/handlers/catalogs/clients.rs`:

```rust
use csgt_crud::{Crud, ExtraButton, Field, Relation, Rule};
use laravel::db::col;

use crate::models::Client;

fn crud() -> Crud<Client> {
    Crud::new()
        .title("Clients")
        .relation("country", Relation::belongs_to("countries", "country_id", "id"))
        .field(Field::text("id").label("Id"))
        .field(Field::text("name").label("Name").rules([Rule::Required, Rule::Max(40.0)]))
        .field(Field::text("country.name AS country_name").label("Country").editable(false))
        .field(Field::combobox("country_id", [(1, "Guatemala"), (2, "Mexico")]).label("Country"))
        .field(Field::multi("tags", Relation::belongs_to_many("tags", "client_tag", "client_id", "tag_id")).label("Tags"))
        .field(Field::boolean("active").label("Active"))
        .field(Field::numeric("balance").label("Balance").decimals(2))
        .hidden("owner_id", 1)
        .filter(col("active").eq(true))
        .extra_button(ExtraButton::new("/clients/{id}/pdf").title("PDF").icon("fa fa-file"))
}

csgt_crud::handlers!(crud);
```

Register the nine routes (`index`, `create`, `store`, `show`, `edit`, `update`, `destroy`, `data`, `detail`):

```rust
csgt_crud::crud_routes!(route, "/catalogs/clients", clients);
```

The listing is `GET /catalogs/clients`; it mounts `<crud-index>`, which asks the same address for its schema (`Accept: application/vnd.csgt.crud-index+json`) and posts to `/data`.

## Fields

`Field::text`, `numeric`, `date`, `datetime`, `time`, `boolean`, `password`, `textarea`, `url`, `summernote`, `combobox(options)`, `enumeration(options)`, `multi(relation)`, `file`, `image`, `secure_file` (the last three are saved through [`store_with` / `update_with`](#uploads)).

A field name is a column of the model (`name`), a column of a declared relation (`country.name AS country_name`), a column of a joined table with `.foreign(false)` and `.left_join(..)`, or a SQL expression (`CONCAT(first, last) AS full_name`). Expressions are part of the declaration: never build them from a request. A column the model does not have, or an undeclared relation, answers `500` naming it.

Options: `.label`, `.editable`, `.show`, `.class`, `.default_value`, `.decimals`, `.width`, `.height`, `.target`, `.foreign`, `.utc`, `.edit_class`, `.rules`.

Opt-ins that keep the PHP behaviour unless you ask for them:

- `Field::readonly()`: the field shows in the create and edit forms (disabled in `CrudForm.vue`) and in the listing, but `store`, `update` and `store_with`/`update_with` never write it, and its rules are not checked. For columns a trigger or the database owns. `.hidden(..)` values are still written.
- `Field::combobox_with(field, || async { Ok(options) })` and `Field::enumeration_with(..)`: the options are read from a closure every time the form is built, so a combobox over a table is never stale. The closure returns `laravel::Result<Vec<(String, String)>>` (value, label).

Rules: `Required`, `Nullable`, `Email`, `Numeric`, `Integer`, `Boolean`, `Url`, `Date`, `Min`, `Max`, `In`, `NotIn`, `Same`, `Unique`. Messages are Laravel's, in English or Spanish.

## The listing

`.filter(condition)`, `.filter_raw(sql)`, `.left_join(..)`, `.query_scope(|query| query.filter(..))` (runs before the totals), `.order_by(column, Direction)`, `.per_page(n)` (`-1` is all), `.show_search`, `.responsive`, `.state_save`, `.row_options(|row| RowOptions::default().destroy(false))`, `.extra_button`, `.extra_action`, `.breadcrumb([Crumb])`, `.show_breadcrumb(false)`.

`Crud::soft_deletes("deleted_at")` makes `destroy` set that datetime column to now instead of running `DELETE`. The listing and its totals, `show`, `detail`, `edit` and `update` then treat those rows as missing (`404`). Without it `destroy` deletes the row. Restoring is the app's to do.

## Permissions

By default nothing can be created, updated or destroyed (`ReadOnly`; the buttons are hidden and the actions answer `403`), while listing and reading stay open: route access is your middleware's job. Apps without an access-control package opt in with `Arc::new(AllowAll)` or `.permissions(CrudPermissions::ALL)`. `.permissions(CrudPermissions { create, update, destroy })` fixes them; otherwise the `Permissions` trait is asked for the module (`.module("catalogs.clients")`, or the handler path without `CRUD_HANDLER_PREFIX`). Bind your own after this provider:

```rust
app.singleton_as(async |_| Ok(Arc::new(MyPermissions) as Arc<dyn Permissions>));
```

The buttons follow it, and the actions answer `403` without the permission.

### Per-route permissions

`crud_routes!` takes an optional closure, called with every route it registers and the name of its handler (`"index"`, `"create"`, `"store"`, `"data"`, `"show"`, `"edit"`, `"detail"`, `"update"` for both `PUT` and `PATCH`, `"destroy"`). Use it to declare what each route needs, for example with `csgt-cancerbero`'s `RoutePermission`:

```rust
use csgt_cancerbero::RoutePermission;

csgt_crud::crud_routes!(route, "/reports/sales", sales, |route, action| {
    // The listing and its data share one permission; everything else keeps the handler-path rule.
    if matches!(action, "index" | "data") {
        route.permission(Acl::requires("reports.sales.index"));
    }
});
```

The closure may add any route option (`.middleware(..)`, `.without_middleware::<T>()`). This crate does not depend on `csgt-cancerbero`: it only hands you each route.

## Forms and Vue

The form is `<crud-form>`; it gets the record, the options and the validation errors as JSON props in single-quoted attributes, so a value with `{{ }}` in it round-trips unchanged. Do not print record values into a template that Vue compiles.

## Uploads

The framework reads uploaded files through typed inputs, so the handler for an upload is yours: validate the file with a `#[laravel::input]` struct, store it, and give the stored name to the CRUD.

```rust
async fn store(request: Request) -> laravel::Result<Response> {
    let form = request.validate::<LogoUpload>().await?;
    let path = form.logo.store("logos").disk("public").await?;

    crud().store_with(&request, Map::from_iter([("logo".to_owned(), json!(path))])).await
}
```

`update_with(&request, &id, extra)` does the same for an edit. Each key must be a declared field and its rules apply. Take `Request` only: `Valid<T>` and `Request` cannot both be handler arguments.
