# 0004. Permissions are a trait this package defines, read-only by default

- Status: accepted
- Date: 2026-12-15

## Context

PHP calls `Cancerbero::crudPermissions('module')` inside `setup()` and passes the array to `setPermissions`. DECISIONES D3: do not depend on `csgt-cancerbero`. `csgt-cancerbero` already has a `CrudPermissions { create, update, destroy }` type and derives permission names from handler paths (its ADR 0002).

## Decision

`csgt_crud::Permissions` is an `#[async_trait]` trait (`crud(&self, &Request, module) -> CrudPermissions`). `CrudServiceProvider` binds `ReadOnly` in the container (nothing may be created, updated or destroyed; listing, `data`, `show` and `detail` stay open because route access is the job of the access-control middleware). An app (or a bridge crate) rebinds it, with `AllowAll` as the explicit opt-in for apps without an access-control package, with `app.singleton_as(async |_| Ok(Arc::new(Mine) as Arc<dyn Permissions>))` after this provider. `.permissions(CrudPermissions::NONE)` on a CRUD wins over the trait.

The module is `.module("catalogs.clients")`, else the handler path of the current route minus `CRUD_HANDLER_PREFIX` (default `app::http::handlers::`) and the action: `app::http::handlers::catalogs::clients::index` is `catalogs.clients`, the same rule cancerbero uses for its permission names.

The server now enforces what PHP only displayed: `create`/`store` need `create`, `edit`/`update` need `update`, `destroy` needs `destroy` (otherwise `403`). PHP left that to the route middleware, which is still the first line; this is the second.

## Consequences

- No dependency between the two packages. A bridge is ten lines: call `Cancerbero::<User>::crud_permissions(request, module)` and map the three booleans.
- The default fails closed, like PHP's (no `setPermissions` hid every button), and the server now also answers `403`. Apps without cancerbero must opt in: `Arc::new(AllowAll)` or `.permissions(CrudPermissions::ALL)`.
- `async-trait` is a dependency because the framework's documented way to register a trait object is `singleton_as` of an `Arc<dyn Trait>`, and async methods in `dyn` traits need it.
