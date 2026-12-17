mod common;

use csgt_crud::{Crud, Field, RowOptions};
use laravel::db::col;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use common::{Client, clients};

fn order(column: u64, dir: &str) -> Value {
    json!([{ "column": column, "dir": dir }])
}

fn filter(column: u64, value: Value) -> Value {
    json!({ "filters": [{ "column": column, "value": value }] })
}

fn page() -> Value {
    json!({ "draw": 3, "start": 0, "length": 50 })
}

fn with(mut input: Value, extra: Value) -> Value {
    input
        .as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    input
}

fn left_joined() -> Crud<Client> {
    Crud::new()
        .field(Field::text("clients.name").label("Name").foreign(false))
        .field(Field::text("countries.name AS country").label("Country").foreign(false))
        .left_join("countries", "countries.id", "=", "clients.country_id")
}

fn bare_types() -> Crud<Client> {
    Crud::new()
        .field(Field::text("name").label("Name"))
        .field(Field::text("secret").label("Secret").show(false))
        .field(Field::time("opens_at").label("Opens"))
        .field(Field::date("born_on").label("Born"))
        .field(Field::datetime("registered_at").label("Created"))
        .field(Field::numeric("balance").label("Balance"))
}

/// Every request of `parity/cases/data-listing.php`, with the declaration it ran against.
fn cases() -> Vec<(&'static str, Crud<Client>, Value)> {
    let two = json!({ "filters": [{ "column": 1, "value": "a" }, { "column": 2, "value": "guat" }] });
    let ignored = json!({ "filters": [
        { "column": "x", "value": "a" }, { "column": 99, "value": "a" }, { "column": 1, "value": "  " },
        { "column": 1 }, "junk", { "column": 1, "value": ["a"] },
    ] });

    vec![
        (
            "first-page",
            clients(),
            json!({ "draw": 1, "start": 0, "length": 3, "order": order(0, "asc") }),
        ),
        (
            "second-page",
            clients(),
            json!({ "draw": 2, "start": 3, "length": 3, "order": order(0, "asc") }),
        ),
        (
            "past-the-end",
            clients(),
            json!({ "draw": 2, "start": 30, "length": 3, "order": order(0, "asc") }),
        ),
        ("no-order", clients(), page()),
        (
            "order-id-desc",
            clients(),
            with(page(), json!({ "order": order(0, "desc") })),
        ),
        (
            "order-name-desc",
            clients(),
            with(page(), json!({ "order": order(1, "desc") })),
        ),
        (
            "order-related",
            clients(),
            with(page(), json!({ "order": order(2, "asc") })),
        ),
        (
            "order-related-desc",
            clients(),
            with(page(), json!({ "order": order(2, "desc") })),
        ),
        (
            "order-expression",
            clients(),
            with(page(), json!({ "order": order(4, "desc") })),
        ),
        (
            "order-unknown-column",
            clients(),
            with(page(), json!({ "order": order(99, "asc") })),
        ),
        (
            "order-two-columns",
            clients(),
            with(
                page(),
                json!({ "order": [{ "column": 5, "dir": "asc" }, { "column": 1, "dir": "desc" }] }),
            ),
        ),
        (
            "order-bad-direction",
            clients(),
            with(page(), json!({ "order": order(1, "sideways") })),
        ),
        ("filter-local", clients(), with(page(), filter(1, json!("a")))),
        ("filter-related", clients(), with(page(), filter(2, json!("mex")))),
        ("filter-multi", clients(), with(page(), filter(3, json!("vip")))),
        ("filter-expression", clients(), with(page(), filter(4, json!("Acme1")))),
        ("filter-two", clients(), with(page(), two)),
        ("filter-trimmed", clients(), with(page(), filter(1, json!("  beta  ")))),
        ("filter-percent", clients(), with(page(), filter(1, json!("%")))),
        ("filter-no-match", clients(), with(page(), filter(1, json!("zzz")))),
        ("filter-ignored", clients(), with(page(), ignored)),
        (
            "filters-not-array",
            clients(),
            with(page(), json!({ "filters": "name" })),
        ),
        ("where", clients().filter(col("active").eq(1)), page()),
        ("where-operator", clients().filter(col("balance").gt(50)), page()),
        ("where-in", clients().filter(col("clients.id").is_in([1, 3, 5])), page()),
        ("where-raw", clients().filter_raw("balance < 100"), page()),
        (
            "query-scope",
            clients()
                .query_scope(|query| query.filter(col("name").ne("Acme")))
                .query_scope(|query| query.filter(col("active").eq(1))),
            with(page(), filter(1, json!("a"))),
        ),
        (
            "left-join",
            left_joined(),
            with(page(), json!({ "order": order(1, "asc") })),
        ),
        (
            "row-options",
            clients().row_options(|row| {
                RowOptions::default()
                    .update(row.is_true("active"))
                    .view(!row.is_true("active"))
            }),
            page(),
        ),
        ("hidden-and-types", bare_types(), page()),
    ]
}

#[laravel::test]
async fn the_data_endpoint_answers_what_the_php_controller_does() -> laravel::Result<()> {
    let expected = common::fixture("data-listing");
    let cases = cases();
    let inputs: Vec<(&str, Value)> = cases.iter().map(|(name, _, input)| (*name, input.clone())).collect();
    let app = common::serve_seeded(cases.into_iter().map(|(name, crud, _)| (name, crud)).collect()).await;
    let mut failures = Vec::new();

    for (name, input) in inputs {
        let actual: Value = app.post(format!("/{name}/data")).json(input).await.json();
        if actual != expected[name] {
            failures.push(format!("{name}:\n  actual   {actual}\n  expected {}", expected[name]));
        }
    }

    assert!(failures.is_empty(), "{}", failures.join("\n"));
    Ok(())
}

#[laravel::test]
async fn a_relation_that_was_not_declared_is_an_error_not_bad_sql() -> laravel::Result<()> {
    let crud = Crud::<Client>::new()
        .field(Field::text("country.name AS country_name"))
        .field(Field::text("name"));
    let app = common::serve_seeded(vec![("broken", crud)]).await;

    app.post("/broken/data").json(page()).await.assert_status(500);
    Ok(())
}

#[laravel::test]
async fn a_field_that_is_not_a_column_of_the_model_is_an_error() -> laravel::Result<()> {
    let app = common::serve(vec![("broken", Crud::<Client>::new().field(Field::text("nickname")))]);

    app.post("/broken/data").json(page()).await.assert_status(500);
    Ok(())
}
