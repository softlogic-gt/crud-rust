# Parity with `csgt/crud` `v8.0.32`

One row per entry of upstream `docs/METHODS.md`. Status: `done`, `changed` (done, deliberately different), `dropped` (with the reason), or `todo` (with the reason and the proposal).

The fixtures in `parity/fixtures/` come from `parity/run.sh`, which installs the PHP package with Composer and runs `parity/cases/*.php` against a throwaway MySQL 8.4, both without network while the cases execute. Fixtures are never edited by hand. Declarations in the tests mirror the ones in the cases.

## Names

| PHP | Rust |
|---|---|
| `class X extends CrudController { setup() }` | `fn crud() -> Crud<Model>` + `csgt_crud::handlers!(crud);` in the handler module |
| `Route::resource` + `ResourceRegistrar` | `csgt_crud::crud_routes!(route, "/uri", module)` |
| `php artisan make:crud` | `make:crud <path> [--model M] [--force]` |
| `vendor:publish` | `crud:publish [--force]` |
| `Cancerbero::crudPermissions($module)` | `Permissions::crud(request, module)` ([ADR 0004](decisions/0004-permissions-trait.md)) |
| `config('app.locale')` | `CRUD_LOCALE` (`en` or `es`, default `en`), layout `CRUD_LAYOUT`, `CRUD_HANDLER_PREFIX` |

## Lifecycle actions

| PHP | Rust | Test | Status |
|---|---|---|---|
| `setup(Request)` aborts `400` until overridden | the declaration is a function you write; nothing to forget | compile time | dropped |
| `callAction`: restore state before each action | a new `Crud` per request, nothing is shared | | dropped |
| `index`: page with columns, filter columns, permissions, breadcrumb, buttons, query string | `Crud::index` renders `csgtcrud::index` (mounts `<crud-index>`) | `pages::the_index_page_mounts_the_vue_component_with_the_schema_address` | changed (Vue only, [D5](decisions/0003-vue-asset-delivery.md)) |
| `index` with `Accept: application/vnd.csgt.crud-index+json`: the schema | `Crud::index` | `pages::the_index_schema_is_what_the_php_package_answers` (fixture `index-schema`) | done |
| `index`: legacy DataTables fallback page | | | dropped (D5) |
| `data`: DataTables JSON, filters, orders, paging | `Crud::data` | `listing::the_data_endpoint_answers_what_the_php_controller_does` (30 requests, fixture `data-listing`) | done |
| `data`: ties ordered by the database | key tie-break | same | changed ([ADR 0005](decisions/0005-listing-query-and-dynamic-rows.md)) |
| `show`: JSON when the request expects JSON, else nothing; missing gives `[]` | `Crud::show` returns the record as JSON, `404` when missing | `persistence::*` (reads rows through `detail`), `pages::a_missing_record_is_a_404` | changed |
| `detail` (route only, no PHP method) | `Crud::detail`, `GET {uri}/{id}/detail` | `routes::crud_routes_register_the_nine_routes_of_a_module` | done |
| `edit`, `create`: form with fields, combos, `uses` | `Crud::edit`, `Crud::create` render `csgtcrud::edit` (mounts `<crud-form>`) | `pages::the_edit_page_hands_the_record_to_vue_as_json_props`, `pages::the_create_page_has_no_record_and_posts_to_the_list` | changed (Vue form; the edit breadcrumb links to the list, PHP linked the record) |
| form values reach the page as printed text | JSON props in single-quoted attributes | `pages::a_record_with_vue_delimiters_round_trips_through_the_form` | changed (carry-over) |
| `store` | `Crud::store` | `persistence::store_update_and_destroy_do_what_the_php_controller_does`, `persistence::validation_answers_with_laravels_messages_and_writes_nothing` | done |
| `update`: validation, ignored and hidden fields, `__tz__` dates, multi attach/detach, JSON or redirect | `Crud::update` | same, fixture `persistence` | changed ([ADR 0006](decisions/0006-form-saving-and-deliberate-differences.md): declared fields only, `date` not shifted, empty multi detaches) |
| `update`/`store`: `file`, `image`, `securefile` uploads | the app's typed handler stores the file and calls `Crud::store_with` / `update_with` with the stored name | `uploads::*` | changed (hook-based; [ADR 0006](decisions/0006-form-saving-and-deliberate-differences.md), [upstream-requests.md](upstream-requests.md)) |
| `destroy`: flash `message`/`type`, JSON `"ok"` or redirect | `Crud::destroy` | `persistence::store_update_and_destroy_do_what_the_php_controller_does` | done |
| permissions only shown, enforced by route middleware | enforced in `create/store/edit/update/destroy` too (`403`) | `pages::the_permissions_contract_decides_the_buttons_and_guards_the_actions`, `closed::*` | changed ([ADR 0004](decisions/0004-permissions-trait.md)) |

## Listing query helpers (private in PHP)

| PHP | Rust | Test | Status |
|---|---|---|---|
| `applyFiltersToQuery`: skips non-array, malformed, non-integer, unknown, empty | `Crud::data` | `listing` cases `filter-ignored`, `filters-not-array`, `filter-trimmed`, `filter-percent`, `filter-no-match` | done |
| `applyColumnFilter`: `whereHas` for multi and relation, raw for expressions, `LIKE %v%` | `EXISTS` subqueries, bound `LIKE` | `listing` cases `filter-local`, `filter-related`, `filter-multi`, `filter-expression`, `filter-two` | done |
| `applyOrderToQuery`: column, expression, relation subquery, unknown column | | `listing` cases `order-*` | done |
| `stripAlias`, `qualifyRelatedColumn` | `field::strip_alias`; related columns are qualified in the subquery | `listing` cases `order-related`, `filter-related` | done |
| `getSelect` | the select list in `listing_query` | `listing::*` | done |

## Field metadata helpers

| PHP | Rust | Test | Status |
|---|---|---|---|
| `getShowFields` | `Crud::shown`, `show_fields` | `fields::the_lists_derived_from_the_fields_match_php` | done |
| `getLocalShowFields` | `Crud::local_show_fields` | same | done |
| `getForeignShowFields` | `Crud::foreign_fields` (grouped by relation) | `fields::foreign_fields_are_grouped_by_relation` | done |
| `getShowMultipleFields` | `Crud::multi_fields` | `fields::the_lists_derived_from_the_fields_match_php` | done |
| `getLocalEditFields`, `getCamposEdit` | `Crud::local_edit_fields`, `edit_fields` | same | done |
| `getFieldOrder` | `Crud::field_order` | same | done |
| `getFilterColumns` | `Crud::filter_columns` | `pages::the_index_schema_is_what_the_php_package_answers` | done |

## Rendering helpers

| PHP | Rust | Test | Status |
|---|---|---|---|
| `generateBreadcrumb` | `breadcrumb::render` (index, edit, create, custom trail) | `pages::breadcrumbs_follow_the_page_and_escape_what_they_print` | changed (no layout whitespace; titles escaped; `{{` broken for Vue; "Edit"/"Add" follow the locale instead of hard-coded "Editar"/"Nuevo") |
| `mostrarBreadcrumb` | `Crud::show_breadcrumb` | same | done |
| `fillCombos` | the form's `combos` | `pages::the_edit_page_hands_the_record_to_vue_as_json_props` | done |
| `getTemplate`, `getLayout`, `getTitle` | | | dropped (the builder is write-only; you set them) |
| `downLevel`, `getQueryString` | private helpers | `persistence::*` (redirects keep `?page=2`) | done |

## Setters

| PHP | Rust | Test | Status |
|---|---|---|---|
| `setModel` | the type parameter `Crud<M>` | `fields::*` | changed |
| `setField` (`field`, `name`, `editable`, `show`, `type`, `class`, `default`, `decimals`, `foreign`, `utc`, `editClass`, `target`) | `Field::<type>(..)` plus `.label`, `.editable`, `.show`, `.class`, `.default_value`, `.decimals`, `.foreign`, `.utc`, `.edit_class`, `.target` | `fields::every_declared_field_has_the_metadata_php_stores` (fixture `field-metadata`) | changed |
| `setField` types `string`, `numeric`, `date`, `datetime`, `time`, `bool`, `password`, `textarea`, `url`, `summernote` | `Field::text`, `numeric`, `date`, `datetime`, `time`, `boolean`, `password`, `textarea`, `url`, `summernote` | same | done |
| `setField` type `combobox` + `collection`, type `enum` + `enumarray` | `Field::combobox(options)`, `Field::enumeration(options)` | `fields::combobox_and_enumeration_options_are_kept_in_order` | done |
| `setField` type `multi` (+ `fetchX`, `fetchXColumn` on the model) | `Field::multi(name, Relation::belongs_to_many(..).label(..))` | `listing` cases `filter-multi`, `persistence` tags | changed |
| `setField` types `file`, `image`, `securefile` (`filepath`, `filewidth`, `fileheight`, `filedisk`) | `Field::file`, `image`, `secure_file`, `.width`, `.height`; listing and metadata; saving through the hook | `pages::the_index_schema_is_what_the_php_package_answers` (`schema-bare`), `uploads::*` | changed (see `update`) |
| `setField` `validationRules` (strings) | `.rules([Rule::Required, Rule::Max(40.0)])` | `rules::every_rule_reports_laravels_message` | changed ([ADR 0002](decisions/0002-typed-builder-over-a-model.md)) |
| `setField` `validationRulesMessage` | | | dropped (messages are the package's, English or Spanish, by `CRUD_LOCALE`) |
| `setField` unknown key or missing type data aborts with `dd` | cannot be written | compile time | dropped |
| key field is not editable, alias `idsinenc{n}` | same | `fields::the_key_column_is_never_editable` | done |
| `setTitle`, `setLayout` | `.title`, `.layout` | `pages::*` | done |
| `setPermissions` (default: every button hidden) | `.permissions(CrudPermissions)`, or the `Permissions` trait; default `ReadOnly` (create, update, destroy denied), `AllowAll` is opt-in | `pages::the_permissions_contract_decides_the_buttons_and_guards_the_actions`, `closed::*` | changed ([ADR 0004](decisions/0004-permissions-trait.md)) |
| `setWhere`, `setWhereIn`, `setWhereRaw` | `.filter(col("x").eq(1))`, `.filter(col("id").is_in([..]))`, `.filter_raw(sql)` | `listing` cases `where`, `where-operator`, `where-in`, `where-raw` | changed |
| `setJoin` (stored, never read) | | | dropped |
| `setLeftJoin` | `.left_join(table, left, op, right)` | `listing` case `left-join` | done |
| `setOrderBy` | `.order_by(column, Direction)` | `pages::the_index_schema_is_what_the_php_package_answers` | changed (direction is an enum, not any string) |
| `setPerPage` | `.per_page(n)` | same | done |
| `setHidden` | `.hidden(field, value)` | `persistence::store_update_and_destroy_do_what_the_php_controller_does` | done |
| `setignoreFields` | `.ignore_field(name)` (`_token`, `_method`, `__tz__` always) | same | done |
| `setBreadcrumb`, `showBreadcrumb` | `.breadcrumb([Crumb])`, `.show_breadcrumb(bool)` | `pages::breadcrumbs_follow_the_page_and_escape_what_they_print` | done |
| `setQueryScope` | `.query_scope(closure)` | `listing` case `query-scope` | done |
| `setRowOptions` | `.row_options(closure returning RowOptions)` | `listing` case `row-options` | done |
| `setExtraButton`, `setExtraAction` | `.extra_button(ExtraButton)`, `.extra_action(ExtraAction)` | `pages::the_index_schema_is_what_the_php_package_answers` | done |
| `setResponsive`, `setShowSearch`, state save | `.responsive`, `.show_search`, `.state_save` | same | done |
| `setLayout` through `getLayout` of the Blade layout | `CRUD_LAYOUT` / `.layout("layouts.app")`, MiniJinja template | `pages::*` | changed |

## Package

| PHP | Rust | Test | Status |
|---|---|---|---|
| `CrudServiceProvider`: views, translations (`es`, `en`) | the provider embeds the views and labels (`resources/lang/{en,es}.json`) | `labels::tests::*`, `provider::*` | changed |
| `ResourceRegistrar`: `data` and `detail` routes | `crud_routes!`; an optional closure configures each route (`.permission(..)`) | `routes::*`, `extensions::crud_routes_can_configure_each_route_by_action` | changed |
| no soft-delete support (`destroy` always `delete()`s) | opt-in `Crud::soft_deletes(column)` | `extensions::soft_deletes_*` | added ([ADR 0007](decisions/0007-opt-in-extensions.md)) |
| no read-only form fields (`editable(false)` hides the field) | opt-in `Field::readonly()` | `extensions::a_readonly_field_shows_in_the_form_but_is_never_written` | added ([ADR 0007](decisions/0007-opt-in-extensions.md)) |
| combobox `collection` is built when the controller is | opt-in `Field::combobox_with` / `enumeration_with` read per request | `extensions::lazy_options_are_read_each_time_the_form_is_built` | added ([ADR 0007](decisions/0007-opt-in-extensions.md)) |
| `make:crud` | `make:crud` writes a handler module | `commands::make_crud_writes_a_handler_module_and_refuses_to_overwrite_it` | changed |
| `vendor:publish` of the JS | `crud:publish` | `commands::crud_publish_copies_the_vue_components` | changed ([ADR 0003](decisions/0003-vue-asset-delivery.md)) |
| `Cancerbero` facade used by the stub | `Permissions` trait | | changed |
