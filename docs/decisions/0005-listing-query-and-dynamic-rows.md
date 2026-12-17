# 0005. The listing is one query with correlated subqueries; rows are decoded by the declared type

- Status: accepted
- Date: 2026-12-15

## Context

PHP's `data()` selects the local columns, eager loads each relation in more queries, and orders by a related column with a correlated subquery built from the Eloquent relation. Rows are PDO rows: the driver gives each value its native type (ints as ints, decimals and dates as strings).

`laravel-rust` 0.3.0's query builder takes SQL fragments only through `db::raw!(AssertSqlSafe(..))`, its rows decode by value (an integral `DECIMAL` also reads as `i64`, a `DATE` also reads as a date-time), and `Row` exposes no column types.

## Decision

- One query selects the local columns, plus `(SELECT column FROM related WHERE related.key = model.fk LIMIT 1) AS alias` for each relation column. Ordering by a related column orders by that subquery; filtering uses `EXISTS (..)`. Multi fields load in one extra query for the page (ordered by the related key, joined with `, `, `""` when none).
- Column filters are bound parameters (`LIKE ?` with `%value%`); the column index is looked up in the declared, shown fields, so only declared columns can be ordered or filtered by.
- A key tie-break (`ORDER BY .., key ASC`) makes pages stable; PHP left ties to the database.
- Raw SQL exists only in the declaration (`CONCAT(..) AS composed`, `filter_raw`, `left_join`), never in request input.
- Rows decode with a hand-written `FromRow` that keeps every reading each column allows, and `render` picks one by the field's declared type (`numeric` is a string with decimals, an integer without; `date`, `datetime` and `time` their own formats; anything else text, then integer). All 30 requests of `parity/cases/data-listing.php` match the PHP answer.

## Consequences

- A relation column costs one subquery per row in the database instead of an eager-load query; both are one round trip for a page of 50.
- A `has_many` relation cannot be shown in a column (PHP could not either, apart from `multi`).
- A text column holding digits is still text (text is read first), but a field declared `numeric` over a text column would be read as text too.
