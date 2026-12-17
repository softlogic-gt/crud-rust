mod common;

use csgt_crud::{Crud, CrudPermissions, Crumb, Direction, ExtraAction, ExtraButton, Field, INDEX_MEDIA_TYPE};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use common::{Client, clients, props};

fn full() -> Crud<Client> {
    clients()
        .permissions(CrudPermissions::ALL)
        .order_by(1, Direction::Desc)
        .per_page(25)
        .extra_action(ExtraAction::new("/clients/import").title("Import").target("_blank"))
        .extra_button(
            ExtraButton::new("/clients/{id}/pdf")
                .title("PDF")
                .icon("fa fa-file")
                .class("btn-warning")
                .confirmed(),
        )
        .extra_button(ExtraButton::new("/clients/log"))
}

fn bare() -> Crud<Client> {
    Crud::new()
        .title("Bare")
        .field(Field::text("name").label("Name").class("text-end"))
        .field(Field::numeric("balance").label("Balance").decimals(2))
        .field(Field::image("secret", "/img/").label("Logo").width(50))
        .show_search(false)
        .responsive(false)
        .permissions(CrudPermissions::NONE)
}

fn partial() -> Crud<Client> {
    clients().permissions(CrudPermissions {
        create: true,
        update: false,
        destroy: true,
    })
}

/// The schema `CrudIndex.vue` reads, for the three declarations of `parity/cases/index-schema.php`.
#[laravel::test]
async fn the_index_schema_is_what_the_php_package_answers() -> laravel::Result<()> {
    let expected = common::fixture("index-schema");
    let app = common::serve(vec![("full", full()), ("bare", bare()), ("partial", partial())]);

    for (name, uri, case) in [
        ("full", "/full?page=2&q=a%20b", "schema-full"),
        ("bare", "/bare", "schema-bare"),
        ("partial", "/partial", "schema-partial"),
    ] {
        let response = app.get(uri).header("accept", INDEX_MEDIA_TYPE).await;
        let mut body: Value = response.json();
        // The fixture was recorded at `/clients`; the routes here are named after the declaration.
        let text = body.to_string().replace(&format!("/{name}"), "/clients");
        body = serde_json::from_str(&text).unwrap();

        assert_eq!(body, expected[case]["body"], "{case}");
        assert_eq!(response.header("content-type"), Some(INDEX_MEDIA_TYPE), "{case}");
        assert_eq!(response.header("cache-control"), Some("no-store, private"), "{case}");
        assert_eq!(response.header("vary"), Some("Accept"), "{case}");
    }

    Ok(())
}

#[laravel::test]
async fn the_index_page_mounts_the_vue_component_with_the_schema_address() -> laravel::Result<()> {
    let app = common::serve(vec![("full", full())]);

    let page = app.get("/full?page=2").await;

    page.assert_ok()
        .assert_see("<crud-index")
        .assert_see("schema-url=\"/full?page=2\"")
        .assert_see("breadcrumb-item active\">Clients");

    Ok(())
}

#[laravel::test]
async fn the_edit_page_hands_the_record_to_vue_as_json_props() -> laravel::Result<()> {
    let app = common::serve_seeded(vec![("clients", common::forms())]).await;

    let page = app.get("/clients/1/edit?page=2").await;

    page.assert_ok()
        .assert_see("action=\"/clients/1?page=2\"")
        .assert_see("method=\"PUT\"")
        .assert_see("cancel-url=\"/clients?page=2\"")
        .assert_see(":record='");
    let record = props(&page.text(), ":record");
    assert_eq!(record["name"], "Acme");
    assert_eq!(record["tags"], json!([1, 2]));
    assert_eq!(
        props(&page.text(), ":combos")["country_id"],
        json!([["1", "Guatemala"], ["2", "Mexico"], ["3", "Belize"]])
    );

    Ok(())
}

/// carry-over.md: form values go to Vue as JSON, so what the user stored comes back unchanged.
#[laravel::test]
async fn a_record_with_vue_delimiters_round_trips_through_the_form() -> laravel::Result<()> {
    let app = common::serve_seeded(vec![("clients", common::forms())]).await;
    let stored = "Eco {{ y }} {{ z }}";
    app.put("/clients/5").form([("name", stored)]).await.assert_redirect();

    let page = app.get("/clients/5/edit").await;
    let text = page.text();
    let record = props(&text, ":record");

    assert_eq!(record["name"], stored);
    assert!(
        !text.contains('\u{200b}'),
        "the delimiter neutraliser must not touch JSON props"
    );

    // The form posts back what it was given.
    app.put("/clients/5")
        .form([("name", record["name"].as_str().unwrap())])
        .await
        .assert_redirect();
    let after: Value = app
        .get("/clients/5/detail")
        .header("accept", "application/json")
        .await
        .json();
    assert_eq!(after["name"], stored);

    Ok(())
}

#[laravel::test]
async fn the_create_page_has_no_record_and_posts_to_the_list() -> laravel::Result<()> {
    let app = common::serve_seeded(vec![("clients", common::forms())]).await;

    let page = app.get("/clients/create?page=3").await;

    page.assert_ok()
        .assert_see("action=\"/clients?page=3\"")
        .assert_see("method=\"POST\"")
        .assert_see(":record='null'");

    Ok(())
}

#[laravel::test]
async fn a_missing_record_is_a_404() -> laravel::Result<()> {
    let app = common::serve_seeded(vec![("clients", common::forms())]).await;

    app.get("/clients/99/edit").await.assert_status(404);
    app.get("/clients/99/detail").await.assert_status(404);
    app.put("/clients/99").form([("name", "x")]).await.assert_status(404);

    Ok(())
}

#[laravel::test]
async fn breadcrumbs_follow_the_page_and_escape_what_they_print() -> laravel::Result<()> {
    let plain = common::forms().title("A <b> {{ x }}");
    let custom = common::forms().breadcrumb([
        Crumb::new("Catalogs").icon("fa fa-book"),
        Crumb::new("Groups").url("/catalogs/groups"),
        Crumb::new("Clients").url("/catalogs/clients").icon("fa fa-users"),
    ]);
    let hidden = common::forms().show_breadcrumb(false);
    let app = common::serve_seeded(vec![("plain", plain), ("custom", custom), ("hidden", hidden)]).await;

    let index = app.get("/plain").await.text();
    assert!(
        index.contains("<li class=\"breadcrumb-item active\">A &lt;b&gt; {\u{200b}{ x }}</li>"),
        "{index}"
    );

    let edit = app.get("/plain/1/edit").await.text();
    assert!(edit.contains("<a href=\"/plain\">"), "{edit}");
    assert!(edit.contains("<i class=\"far fa-pencil\"></i> Edit"), "{edit}");
    let create = app.get("/plain/create").await.text();
    assert!(create.contains("<i class=\"far fa-plus-circle\"></i> Add"), "{create}");

    let custom_index = app.get("/custom").await.text();
    assert!(custom_index.contains("<li class=\"breadcrumb-item active\"><i class=\"fa fa-book\"></i> Catalogs</li>"));
    assert!(custom_index.contains("<li class=\"breadcrumb-item\"><a href=\"/catalogs/groups\">Groups</a></li>"));
    let custom_edit = app.get("/custom/1/edit").await.text();
    assert!(
        custom_edit.contains("<a href=\"/custom\"><i class=\"fa fa-users\"></i> Clients</a>"),
        "{custom_edit}"
    );

    let hidden_page = app.get("/hidden").await.text();
    assert!(!hidden_page.contains("breadcrumb"));

    Ok(())
}

#[laravel::test]
async fn the_permissions_contract_decides_the_buttons_and_guards_the_actions() -> laravel::Result<()> {
    let locked = common::forms().module("locked");
    let readonly = common::forms().module("readonly");
    let app = common::serve_seeded(vec![("locked", locked), ("readonly", readonly)]).await;
    let schema = |uri: &'static str| app.get(uri).header("accept", INDEX_MEDIA_TYPE);

    let body: Value = schema("/locked").await.json();
    assert_eq!(
        (&body["createUrl"], &body["editUrl"], &body["deleteUrl"]),
        (&Value::Null, &Value::Null, &Value::Null)
    );
    let body: Value = schema("/readonly").await.json();
    assert_eq!(
        (
            body["createUrl"].is_null(),
            body["editUrl"].is_null(),
            body["deleteUrl"].is_null()
        ),
        (true, false, true)
    );

    app.get("/locked/create").await.assert_status(403);
    app.get("/locked/1/edit").await.assert_status(403);
    app.post("/locked").form([("name", "x")]).await.assert_status(403);
    app.put("/locked/1").form([("name", "x")]).await.assert_status(403);
    app.delete("/locked/1").await.assert_status(403);
    app.get("/readonly/1/edit").await.assert_ok();
    app.delete("/readonly/1").await.assert_status(403);

    Ok(())
}
