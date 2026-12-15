# 0003. The Vue components ship as source in the crate; `crud:publish` copies them into the app

- Status: accepted
- Date: 2026-12-15

## Context

DECISIONES D5: the index is Vue only. `CrudIndex.vue` (from `csgt/crud` 8.0.32) needs `axios` and `@fortawesome/fontawesome-svg-core` and is compiled by the app's Vite, like the rest of its Vue. The app-template already mounts Vue with `csgt-layout` and registers page components in `resources/js/app.js` (`packages/csgt-utils/app-template`, ADR 0001: printed values get a zero-width space inside `{{`, so values reach components as JSON props).

The package could ship a prebuilt bundle (`app.routing().assets("csgtcrud", embed!("dist"))` and a `<script>`), a path dependency on an npm package, or the `.vue` sources.

## Decision

The crate embeds `resources/js/CrudIndex.vue` (verbatim from upstream) and `resources/js/CrudForm.vue` (new: the form of `edit.blade.php` as a component, since the carry-over rule keeps record values out of printed text) with `include_str!`. `php artisan vendor:publish` becomes `crud:publish`: it writes both to `resources/js/vendor/csgt-crud/` (never over existing files without `--force`) and tells the app to register `crud-index` and `crud-form` in `resources/js/app.js`.

The package's views (`csgtcrud::index`, `csgtcrud::edit`) are embedded and namespaced. They extend the layout named by `CRUD_LAYOUT` (default `layouts.app`, blocks `title`, `page_title`, `breadcrumb`, `content`) and only mount the components.

## Consequences

- The app keeps one Vite build and one Vue instance; no second runtime or CSS bundle, no duplicated Vue.
- Upgrading the package means running `crud:publish --force` and reviewing the diff. The command is the same step an app already takes for `vendor:publish`.
- `axios` and `@fortawesome/fontawesome-svg-core` must be in the app's `package.json` (PHP already required them).
- The components are compile-checked here with `@vue/compiler-sfc` but have no browser tests; the server contract they read is covered by `tests/pages.rs` and the fixtures.
