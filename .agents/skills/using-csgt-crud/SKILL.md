---
name: using-csgt-crud
description: How to use csgt-crud in a Laravel for Rust application. Declarative CRUD screens for CSGT apps: listing, filters, forms and validation on Laravel for Rust. Load it before writing code that touches this package.
---

# Using csgt-crud

Declarative CRUD screens for CSGT apps: listing, filters, forms and validation on Laravel for Rust.

## Install

```toml
[dependencies]
csgt-crud = { git = "https://github.com/softlogic-gt/crud-rust", tag = "v0.3.0" }
```

## API

```rust
fn crud() -> Crud<Client> {
    Crud::new()
        .title("Clients")
        .relation("country", Relation::belongs_to("countries", "country_id", "id"))
        .field(Field::text("name").label("Name").rules([Rule::Required, Rule::Max(40.0)]))
        .field(Field::text("country.name AS country_name").label("Country").editable(false))
        .field(Field::multi("tags", Relation::belongs_to_many("tags", "client_tag", "client_id", "tag_id")))
        .filter(col("active").eq(true))
}

csgt_crud::handlers!(crud);                              // the nine handlers of the module
csgt_crud::crud_routes!(route, "/clients", clients);     // their nine routes
```

- Scaffold with `make:crud catalogs/clients --model Client`; copy the Vue components with `crud:publish` and register `crud-index` and `crud-form`.
- Fields are typed constructors (`Field::text`, `numeric`, `date`, `datetime`, `time`, `boolean`, `password`, `textarea`, `url`, `summernote`, `combobox`, `enumeration`, `multi`, `file`, `image`, `secure_file`). A column the model lacks, or an undeclared relation, answers `500` with its name.
- Listing: `.filter`, `.filter_raw`, `.left_join`, `.query_scope`, `.order_by`, `.per_page`, `.row_options`, `.extra_button`, `.extra_action`, `.breadcrumb`.
- Permissions: `.permissions(CrudPermissions)` or the `Permissions` trait. The default is read-only (create, update and destroy denied, `403`); opt in to everything with `Arc::new(AllowAll)`.
- Settings: `CRUD_LOCALE` (`en`/`es`), `CRUD_LAYOUT`, `CRUD_HANDLER_PREFIX`.
- Uploads: the app's handler validates the file with its own `#[laravel::input]` struct (`request.validate::<T>()`), stores it, and calls `Crud::store_with(&request, extra)` / `update_with(&request, &id, extra)` with the stored name.
- Never print record values into Vue-compiled markup: the form takes them as JSON props.

Full guide: [`docs/usage.md`](../../../docs/usage.md).

## Coming from PHP

[`docs/parity.md`](../../../docs/parity.md) maps each `csgt/crud` call to its Rust equivalent.
