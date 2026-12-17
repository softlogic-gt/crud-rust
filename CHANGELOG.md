# Changelog

All notable changes to this package are documented here. Versions follow the `laravel-rust` minor they support (`0.3.x` ↔ `laravel-rust 0.3`).

## Unreleased

- Repository created from the csgt package template.
- `Crud<M>`: typed builder for listing, filters, forms and validation over a `#[model]`, with declared relations.
- Actions `index` (Vue schema and page), `data`, `create`, `store`, `edit`, `update`, `destroy`, `show`, `detail`; `handlers!` and `crud_routes!`.
- `Permissions` trait (read-only by default; `AllowAll` is opt-in), `Rule` validation with English and Spanish messages, UTC date handling with `__tz__`.
- `CrudIndex.vue` (upstream) and `CrudForm.vue`; `make:crud` and `crud:publish` commands.
- `store_with` / `update_with` save uploads: the app's typed handler stores the file and passes the stored name.
