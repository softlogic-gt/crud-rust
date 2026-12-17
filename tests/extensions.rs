mod common;

use csgt_crud::{Crud, CrudPermissions, Direction, Field, RowOptions};
use laravel::db::query;
use laravel::http::{Next, Request, Response, middleware};
use laravel::routing::Router;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use common::{Client, props};

fn screen() -> Crud<Client> {
    Crud::new()
        .title("Clients")
        .permissions(CrudPermissions::ALL)
        .field(Field::text("id"))
        .field(Field::text("name"))
        .field(Field::text("secret").readonly())
}

async fn listed(app: &Application) -> u64 {
    let body: Value = app
        .post("/clients/data")
        .json(json!({ "draw": 1, "start": 0, "length": 10 }))
        .await
        .json();

    body["recordsTotal"].as_u64().expect("a total")
}

async fn detail(app: &Application, id: u64) -> Value {
    app.get(format!("/clients/{id}/detail"))
        .header("accept", "application/json")
        .await
        .json()
}

async fn deleted_at(app: &Application, id: u64) -> Option<String> {
    app.scope(async || {
        query!("SELECT CAST(deleted_at AS CHAR) FROM clients WHERE id = {id}")
            .scalar::<Option<String>>()
            .await
            .expect("the row reads")
            .flatten()
    })
    .await
}

#[laravel::test]
async fn without_soft_deletes_destroy_removes_the_row() -> laravel::Result<()> {
    let app = common::serve_seeded(vec![("clients", screen())]).await;

    app.delete("/clients/2").await.assert_redirect_to("/clients");
    assert_eq!(listed(&app).await, 6);
    app.get("/clients/2/detail")
        .header("accept", "application/json")
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test]
async fn soft_deletes_set_the_column_and_hide_the_row() -> laravel::Result<()> {
    let app = common::serve_seeded(vec![("clients", screen().soft_deletes("deleted_at"))]).await;

    app.delete("/clients/2").await.assert_redirect_to("/clients");
    assert!(
        deleted_at(&app, 2).await.is_some(),
        "the column holds the deletion time"
    );
    assert_eq!(deleted_at(&app, 1).await, None);

    assert_eq!(listed(&app).await, 6);
    app.get("/clients/2/detail")
        .header("accept", "application/json")
        .await
        .assert_status(404);
    app.get("/clients/2").await.assert_status(404);
    app.get("/clients/2/edit").await.assert_status(404);
    app.put("/clients/2").form([("name", "Back")]).await.assert_status(404);
    app.get("/clients/1/edit").await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn soft_deletes_work_with_the_listing_filters_and_json() -> laravel::Result<()> {
    let crud = screen()
        .soft_deletes("deleted_at")
        .order_by(1, Direction::Desc)
        .row_options(|row| RowOptions::default().destroy(row.id() != &json!(1)));
    let app = common::serve_seeded(vec![("clients", crud)]).await;

    app.delete("/clients/3")
        .header("accept", "application/json")
        .await
        .assert_ok();
    let found: Value = app
        .post("/clients/data")
        .json(json!({
            "draw": 2, "start": 0, "length": 10,
            "filters": [{ "column": 1, "value": "a" }],
            "order": [{ "column": 1, "dir": "asc" }],
        }))
        .await
        .json();
    assert_eq!(found["recordsTotal"], 6);
    assert_eq!(
        found["recordsFiltered"], 4,
        "Acme, Beta, Delta and Gamma match; Cielo is gone"
    );
    assert_eq!(found["data"][0]["1"], "Acme");

    Ok(())
}

#[laravel::test]
async fn a_readonly_field_shows_in_the_form_but_is_never_written() -> laravel::Result<()> {
    let app = common::serve_seeded(vec![("clients", screen())]).await;

    let form = app.get("/clients/1/edit").await.text();
    let fields = props(&form, ":fields");
    let flag = |name: &str| {
        fields
            .as_array()
            .expect("fields")
            .iter()
            .find(|field| field["field"] == name)
            .unwrap_or_else(|| panic!("{name} is in the form"))["readonly"]
            .clone()
    };
    assert_eq!(flag("secret"), true);
    assert_eq!(flag("name"), false);
    assert_eq!(
        props(&form, ":record")["secret"],
        "s1",
        "the form shows the stored value"
    );

    app.put("/clients/1")
        .form([("name", "Uno"), ("secret", "hacked")])
        .await
        .assert_redirect_to("/clients");
    let stored = detail(&app, 1).await;
    assert_eq!(stored["name"], "Uno");
    assert_eq!(stored["secret"], "s1");

    let created: Value = app
        .post("/clients")
        .json(json!({ "name": "Nuevo", "secret": "hacked" }))
        .await
        .json();
    assert_eq!(
        created.get("secret"),
        None,
        "the response does not echo what was not written"
    );
    assert_eq!(detail(&app, 8).await["secret"], Value::Null);

    Ok(())
}

#[laravel::test]
async fn lazy_options_are_read_each_time_the_form_is_built() -> laravel::Result<()> {
    let crud = Crud::<Client>::new()
        .permissions(CrudPermissions::ALL)
        .field(Field::text("name"))
        .field(Field::combobox_with("country_id", || async {
            let rows = query!("SELECT id, name FROM countries ORDER BY id")
                .select_as::<(u64, String)>()
                .await?;

            Ok(rows.into_iter().map(|(id, name)| (id.to_string(), name)).collect())
        }))
        .field(Field::enumeration_with("notes", || async {
            Ok(vec![("a".to_owned(), "Alpha".to_owned())])
        }));
    let app = common::serve_seeded(vec![("clients", crud)]).await;

    let combos = |html: String| props(&html, ":combos");
    let first = combos(app.get("/clients/create").await.text());
    assert_eq!(
        first["country_id"],
        json!([["1", "Guatemala"], ["2", "Mexico"], ["3", "Belize"]])
    );
    assert_eq!(first["notes"], json!([["a", "Alpha"]]));

    app.scope(async || {
        query!("INSERT INTO countries (id, name) VALUES (9, 'Peru')")
            .insert()
            .await
            .expect("inserts");
    })
    .await;
    assert_eq!(
        combos(app.get("/clients/1/edit").await.text())["country_id"][3],
        json!(["9", "Peru"])
    );

    Ok(())
}

mod handlers {
    pub mod clients {
        use csgt_crud::{Crud, CrudPermissions, Field};

        use crate::Client;

        fn crud() -> Crud<Client> {
            Crud::new()
                .title("Clients")
                .field(Field::text("name"))
                .permissions(CrudPermissions::ALL)
        }

        csgt_crud::handlers!(crud);
    }
}

#[middleware]
async fn forbidden(_request: Request, _next: Next) -> laravel::Result<Response> {
    laravel::abort!(418);
}

#[laravel::test]
async fn crud_routes_can_configure_each_route_by_action() -> laravel::Result<()> {
    let app = common::configure()
        .with_routing(|routing, _| {
            routing.web(|route: &mut Router| {
                use handlers::clients;

                csgt_crud::crud_routes!(route, "/clients", clients, |route, action| {
                    if action == "destroy" {
                        route.middleware(forbidden);
                    }
                });
            });
        })
        .create();
    app.scope(async || common::seed().await.expect("the dataset loads"))
        .await;

    app.get("/clients/1/detail").await.assert_ok();
    app.delete("/clients/1").await.assert_status(418);

    Ok(())
}
