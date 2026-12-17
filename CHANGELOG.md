# Changelog

All notable changes to this package are documented here. Versions follow the `laravel-rust` minor they support (`0.3.x` ↔ `laravel-rust 0.3`).

## Unreleased

- `Crud::soft_deletes(column)`: `destroy` sets the column instead of deleting, and the listing, `show`, `detail`, `edit` and `update` skip those rows. Opt-in.
- `Field::readonly()`: shown in the forms (disabled in `CrudForm.vue`) and the listing, never written by `store`/`update`. Opt-in.
- `Field::combobox_with` and `Field::enumeration_with`: options read from an async closure each time the form is built. Opt-in.
- `crud_routes!` accepts a closure `|route, action|` called with every generated route, to set `.permission(..)` or middleware per route.

- Repository created from the csgt package template.
- `Crud<M>`: typed builder for listing, filters, forms and validation over a `#[model]`, with declared relations.
- Actions `index` (Vue schema and page), `data`, `create`, `store`, `edit`, `update`, `destroy`, `show`, `detail`; `handlers!` and `crud_routes!`.
- `Permissions` trait (read-only by default; `AllowAll` is opt-in), `Rule` validation with English and Spanish messages, UTC date handling with `__tz__`.
- `CrudIndex.vue` (upstream) and `CrudForm.vue`; `make:crud` and `crud:publish` commands.
- `store_with` / `update_with` save uploads: the app's typed handler stores the file and passes the stored name.
