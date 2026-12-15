mod common;

use common::props;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

async fn tags(app: &Application, id: u64) -> Value {
    props(&app.get(format!("/clients/{id}/edit")).await.text(), ":record")["tags"].clone()
}

async fn row(app: &Application, id: u64) -> Value {
    let response = app
        .get(format!("/clients/{id}/detail"))
        .header("accept", "application/json")
        .await;
    if response.status() == 404 {
        Value::Null
    } else {
        response.json()
    }
}

#[laravel::test]
async fn store_update_and_destroy_do_what_the_php_controller_does() -> laravel::Result<()> {
    let expected = common::fixture("persistence");
    let app = common::serve_seeded(vec![("clients", common::forms())]).await;

    app.post("/clients?page=2")
        .form([
            ("_token", "x"),
            ("ignored", "nope"),
            ("name", "Nova"),
            ("country_id", "2"),
            ("tags[]", "1"),
            ("tags[]", "3"),
            ("balance", "12.5"),
            ("active", "1"),
            ("notes", "Hello"),
        ])
        .await
        .assert_redirect_to("/clients?page=2");
    assert_eq!(row(&app, 8).await, expected["store-row"]);
    assert_eq!(tags(&app, 8).await, json!([1, 3]));

    let created: Value = app
        .post("/clients")
        .json(json!({ "name": "Json", "balance": "1" }))
        .await
        .json();
    assert_eq!(created, expected["store-json"]["json"]);
    assert_eq!(row(&app, 9).await, expected["store-json-row"]);

    app.post("/clients")
        .form([("name", "Lonely")])
        .await
        .assert_redirect_to("/clients");
    assert_eq!(tags(&app, 10).await, json!([]));

    app.put("/clients/1?page=2")
        .form([
            ("name", "Acme 2"),
            ("country_id", "3"),
            ("tags[]", "2"),
            ("active", "0"),
            ("balance", "99"),
        ])
        .await
        .assert_redirect_to("/clients?page=2");
    assert_eq!(row(&app, 1).await, expected["update-row"]);
    assert_eq!(tags(&app, 1).await, json!([2]));

    // A request without the multi key leaves the rows alone (PHP's `update-clears-multi` case)...
    app.put("/clients/3")
        .form([("name", "Cielo")])
        .await
        .assert_redirect_to("/clients");
    assert_eq!(tags(&app, 3).await, json!([1, 2, 3]));
    // ...and an empty value, which is what the Vue form posts for an empty selection, detaches them all.
    app.put("/clients/3")
        .form([("name", "Cielo"), ("tags", "")])
        .await
        .assert_redirect_to("/clients");
    assert_eq!(tags(&app, 3).await, json!([]));

    let updated: Value = app.put("/clients/2").json(json!({ "name": "Beta 2" })).await.json();
    assert_eq!(updated, expected["update-json"]["json"]);

    app.put("/clients/5")
        .form([("name", "Eco {{ y }}")])
        .await
        .assert_redirect_to("/clients");
    assert_eq!(row(&app, 5).await, expected["update-template-text-row"]);

    app.put("/clients/4")
        .form([
            ("name", "Delta"),
            ("registered_at", "2026-05-01 10:00:00"),
            ("born_on", "2026-05-01"),
            ("__tz__", "-6"),
        ])
        .await
        .assert_redirect_to("/clients");
    assert_eq!(row(&app, 4).await, expected["date-utc-row"]);

    app.put("/clients/6")
        .form([("name", "Fenix"), ("registered_at", "2026-05-01 10:00:00")])
        .await;
    assert_eq!(row(&app, 6).await, expected["date-no-tz-row"]);

    let gone = app.delete("/clients/7").await;
    gone.assert_redirect_to("/clients");
    gone.assert_session_has("message", "Record deleted succesfully");
    gone.assert_session_has("type", "warning");
    assert_eq!(row(&app, 7).await, Value::Null);
    let removed: Value = app
        .delete("/clients/6")
        .header("accept", "application/json")
        .await
        .json();
    assert_eq!(removed, expected["destroy-json"]["json"]);
    let missing: Value = app
        .delete("/clients/99")
        .header("accept", "application/json")
        .await
        .json();
    assert_eq!(missing, expected["destroy-missing"]["json"]);

    Ok(())
}

#[laravel::test]
async fn validation_answers_with_laravels_messages_and_writes_nothing() -> laravel::Result<()> {
    let expected = common::fixture("persistence");
    let app = common::serve_seeded(vec![("clients", common::forms())]).await;
    let cases = [
        ("invalid-required", json!({ "name": "" })),
        ("invalid-max", json!({ "name": "x".repeat(21) })),
        ("invalid-numeric", json!({ "name": "ok", "balance": "abc" })),
        ("invalid-min", json!({ "name": "ok", "balance": "-1" })),
        ("invalid-two", json!({ "balance": "-1" })),
    ];

    for (case, input) in cases {
        let response = app.post("/clients").json(input).await;
        response.assert_status(422);
        let body: Value = response.json();

        assert_eq!(body["errors"], expected[case]["validation"], "{case}");
    }
    // A failed form goes back to the page with the errors flashed.
    app.post("/clients").form([("name", "")]).await.assert_redirect();
    let rows = app.get("/clients/8/detail").await;
    rows.assert_status(404);

    Ok(())
}
