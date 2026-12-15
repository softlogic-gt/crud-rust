# Requests for `laravel-rust`

Things this package could drop or simplify if the framework had them.

| Request | Why | Where it bites |
|---|---|---|
| `Request::file(name)` / `Request::files()` returning `UploadedFile`s by name | The CRUD's field list is known at run time, so file, image and securefile fields need an app handler plus `store_with` / `update_with`. | [ADR 0006](decisions/0006-form-saving-and-deliberate-differences.md) |
| Column types on `db::Row` (or a dynamic `Value` decode) | Rows of a run-time column list are decoded by trying each type, and the declared field type decides which reading wins. | [ADR 0005](decisions/0005-listing-query-and-dynamic-rows.md) |
| `resource!` callable from another macro (it needs the caller's `route` identifier) | `crud_routes!` registers the nine routes by hand. | `src/macros.rs` |
| Route names or metadata | The module for permissions comes from the handler path. | [ADR 0004](decisions/0004-permissions-trait.md) |
