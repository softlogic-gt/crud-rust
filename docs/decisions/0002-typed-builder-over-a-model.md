# 0002. A typed builder over a `#[model]`, with relations declared

- Status: accepted
- Date: 2026-12-15

## Context

PHP declares a screen by subclassing `CrudController`, overriding `setup()` and calling `setField([...])` with an array of strings. Unknown keys are caught at run time (`dd`), a `combobox` without a `collection` is caught at run time, relations are found by calling methods on an Eloquent model (`fetchTags()`, `fetchTagsColumn()`), and the router caches one controller instance whose state `callAction` has to restore. DECISIONES D6 asked for a typed builder, generic over a `#[model]`, with fields and relations declared in the builder.

Facts about `laravel-rust` 0.3.0 that shape it: a `#[model]` gives `M::META` (table, key, columns, timestamps) and `FromRow`, but no relation reflection by name; the query builder takes typed values; validation is macro-based and has no runtime rule strings.

## Decision

`Crud<M: Model + Serialize>` is built where the handlers are, on every request (`fn crud() -> Crud<Client>`; `handlers!(crud)` defines the nine handlers around it):

- A field is made by a constructor per type (`Field::text`, `numeric`, `combobox(options)`, `multi(relation)`, `image(path)`...), so a combobox without options or an image without a path cannot be written. Options are builders (`label`, `rules`, `class`, `decimals`...).
- A relation is declared once (`.relation("country", Relation::belongs_to("countries", "country_id", "id"))`) and named by the fields that use it (`country.name AS country_name`). A multi field carries its own `Relation::belongs_to_many(table, pivot, pivot_key, related_key)`; `.label(..)` replaces PHP's `fetch<Field>Column()`.
- `where`, `whereIn` and `whereRaw` are `filter(Condition)` and `filter_raw(sql)`; `setQueryScope` and `setRowOptions` are closures.
- Validation rules are a `Rule` enum (`Required`, `Max(40.0)`, `Unique {..}`...) with Laravel's English and Spanish messages, because the framework's validators are typed structs and cannot be driven by a runtime field list.
- A field that names a column the model does not have, or a relation that was not declared, answers `500` with a message that says which, not a SQL error.
- There is no shared controller state: each request builds its own `Crud`, so `callAction`'s state restore has nothing to do.

## Consequences

- Wrong declarations fail to compile or fail on the first request with a clear message; PHP's `dd(...)` and "must override setup" go away.
- The declaration runs on every request, like PHP's `setup()`. Combobox options that come from the database are read there.
- Fields on expressions (`CONCAT(..) AS composed`) and joined columns remain strings: they are part of the declaration, never of a request. The docs say so.
- The typed model is only used for its table, key and column names. Rows are decoded dynamically (ADR 0005) because the shown columns are a runtime list.
