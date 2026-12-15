mod common;

use csgt_crud::{Crud, Field, Rule};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use common::Client;

fn checked() -> Crud<Client> {
    Crud::new()
        .field(Field::text("name").rules([
            Rule::Required,
            Rule::Unique {
                table: "clients".into(),
                column: "name".into(),
                key_column: "id".into(),
            },
        ]))
        .field(Field::text("secret").rules([Rule::Email]))
        .field(Field::text("notes").rules([Rule::Url, Rule::In(vec!["https://a.test".into()])]))
        .field(Field::numeric("balance").rules([Rule::Integer, Rule::Min(1.0), Rule::Max(9.0)]))
        .field(Field::boolean("active").rules([Rule::Boolean]))
        .field(Field::date("born_on").rules([Rule::Date]))
        .field(Field::text("country_id").rules([Rule::NotIn(vec!["9".into()]), Rule::Same("name".into())]))
}

async fn errors(app: &Application, uri: &str, input: Value) -> Value {
    let response = app.post(uri).json(input).await;
    response.assert_status(422);

    response.json()["errors"].clone()
}

#[laravel::test]
async fn every_rule_reports_laravels_message() -> laravel::Result<()> {
    let app = common::serve_seeded(vec![("checked", checked())]).await;

    let found = errors(
        &app,
        "/checked",
        json!({
            "name": "Acme", "secret": "nope", "notes": "not a url", "balance": "1.5", "active": "maybe",
            "born_on": "yesterday", "country_id": "9",
        }),
    )
    .await;

    assert_eq!(found["name"], json!(["The name has already been taken."]));
    assert_eq!(
        found["secret"],
        json!(["The secret field must be a valid email address."])
    );
    assert_eq!(found["notes"][0], "The notes field must be a valid URL.");
    assert_eq!(found["balance"], json!(["The balance field must be an integer."]));
    assert_eq!(found["active"], json!(["The active field must be true or false."]));
    assert_eq!(found["born_on"], json!(["The born on field must be a valid date."]));
    assert_eq!(
        found["country_id"],
        json!([
            "The selected country id is invalid.",
            "The country id field and name must match."
        ])
    );

    let high = errors(&app, "/checked", json!({ "name": "Unique", "balance": "10" })).await;
    assert_eq!(
        high["balance"],
        json!(["The balance field must not be greater than 9."])
    );

    Ok(())
}

#[laravel::test]
async fn unique_ignores_the_row_being_edited() -> laravel::Result<()> {
    let app = common::serve_seeded(vec![("checked", checked())]).await;

    // "Acme" is client 1: it may keep its own name, no other client may take it.
    app.put("/checked/1").json(json!({ "name": "Acme" })).await.assert_ok();
    let taken = app.put("/checked/2").json(json!({ "name": "Acme" })).await;
    taken.assert_status(422);

    Ok(())
}
