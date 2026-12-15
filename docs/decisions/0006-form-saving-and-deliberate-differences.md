# 0006. Saving: what is written, dates, multi fields, uploads

- Status: accepted
- Date: 2026-12-15

## Context

PHP's `update()` merges `$request->all()` (query string included) into `Model::create/update`, so what is saved depends on the model's `$fillable`, and a missing `multi` key detaches nothing on update (it is reset to `[]` and the relation is detached and re-attached... only for keys that exist in the request). Dates go through Carbon, uploads through the request's files.

## Decision

- Only the declared, editable, local fields and the hidden fields are written. Anything else in the request is ignored (the PHP behaviour with `$fillable` set, which the fixtures use; without it PHP failed with an unknown column).
- Empty strings are written as `NULL`; `bool` is `1`/`0`; a blank `password` is skipped, otherwise hashed with `laravel::hash::make`. The primary key and computed fields are never written. `created_at`/`updated_at` (from the model's `META`) are set because table-level writes do not maintain them.
- `datetime` fields with `utc` and a `__tz__` hours value are converted to UTC (`-6` turns local 10:00 into 16:00 UTC), as Carbon's `shiftTimezone($tz)->setTimezone('UTC')` does. **Deliberate difference:** `date` fields are stored as typed, because shifting a midnight date by the browser's offset moves it a day for time zones east of UTC. The `CrudForm.vue` component shows UTC values in the browser's zone and posts `__tz__`.
- A `multi` key that is **absent** leaves the rows alone (parity); a key that is present but empty (`tags=""` or `[]`) detaches all. The Vue form always posts the key, so an emptied selection clears the relation, which PHP's form could not do over HTTP.
- `store` answers JSON (what was written plus the id) or redirects to the list with the query string; `update` answers the fresh row or redirects to the list. `destroy` flashes `message`/`type` and answers `"ok"` for JSON, even for a missing id, as PHP does.
- Validation failures use the framework's `InvalidInput`: `422` with `errors` for JSON, a redirect back with old input and errors for pages. Messages are Laravel's wording, English and Spanish.
- `show` and `detail` both return the record as JSON; a missing record is `404` (PHP: `show` printed `[]` or nothing, and had no `detail`).
- **Uploads go through a hook.** `laravel-rust` 0.3.0 reaches uploaded files only through typed `UploadedFile` fields (`Valid<T>` or `request.validate::<T>()`), and a field list known at run time cannot be turned into such a struct. So the app's handler takes the file with its own `#[laravel::input]` struct, stores it (`file.store("logos").disk("public")`), and calls `Crud::store_with(&request, extra)` or `update_with(&request, id, extra)` with `{"logo": stored_name}`. The extra keys must be declared fields (any type), are validated by their rules and written with the rest. The handler takes `Request` only: `Valid<T>` and `Request` cannot both be arguments. Tested with a real multipart upload into a faked disk (`tests/uploads.rs`). The upstream request for `Request::file(name)` stays in `docs/upstream-requests.md`.

## Consequences

- Saving is safer than PHP's (no mass assignment of arbitrary request keys, no hidden-field override by the user) and mostly byte-compatible with it for the declared fields (`parity/cases/persistence.php`).
- Apps with upload fields write a small handler for them, in place of PHP's automatic move into `public_path()`; the file name generation and storage disk are the app's to choose (PHP's `securefile` previous-file deletion is the app's to do as well).
