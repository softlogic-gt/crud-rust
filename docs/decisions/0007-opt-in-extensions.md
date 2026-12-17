# 0007. Opt-in extensions beyond the PHP package

- Status: accepted
- Date: 2026-12-17

## Context

The first app on this crate (barbershop-rust) needed four things PHP's `csgt/crud` v8.0.32 does not have (checked in `upstream/crud`: `destroy` always calls `delete()`, an editable field is always posted and written, combobox collections are built with the controller, and `Route::resource` registers routes the app cannot decorate):

1. soft deletes,
2. fields that show in the form but are never written (columns a trigger owns),
3. combobox options read from the database per request,
4. a permission per generated route.

## Decision

Each is an opt-in; without it every behaviour and fixture is unchanged.

- `Crud::soft_deletes(column)`: `record_query` (used by `show`, `detail`, `edit`, `update`, `destroy`) and the listing query add `column IS NULL`; `destroy` runs `UPDATE column = now` (UTC, like `created_at`). Restoring and purging are the app's. The column need not be in the model.
- `Field::readonly()`: the field stays `editable` (so it is in the form and its schema carries `readonly: true`, which `CrudForm.vue` renders as `disabled`) but `values`, the JSON echo of `store`, validation, `extra` keys and multi syncing skip it. `hidden` values are server-side and still written.
- `Field::combobox_with` / `enumeration_with`: the field holds an `Arc` closure returning a boxed future of `(value, label)` pairs; `combos()` awaits it on each form render. The closure takes no request (use the framework's ambient request/DB scope).
- `crud_routes!(route, uri, module, |route, action| ..)`: the closure is called with each `&mut Route` and the handler name. The crate stays independent of `csgt-cancerbero`: the app calls `RoutePermission::permission` itself. The closure type is pinned by a hidden helper function, so closures need no annotations.

## Consequences

- Apps get these without wrapping handlers or forking the Vue form.
- Soft deletes do not cover relations: a soft-deleted row is still reachable through foreign keys, pivot tables and joins the app declares.
- A readonly field is not validated; if it must be valid, validate it where it is written.
- Lazy options cost one query per render per field; the closure may cache.
