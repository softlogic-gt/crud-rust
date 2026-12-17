mod common;

use csgt_crud::{Crud, CrudPermissions, Field, Rule};
use laravel::http::client::Attachment;
use laravel::http::{Request, UploadedFile};
use laravel::prelude::*;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::{Map, json};

use common::Client;

#[laravel::input]
#[validate(anyone)]
pub struct LogoUpload {
    #[validate(image, max_kilobytes(2048))]
    logo: UploadedFile,
}

fn crud() -> Crud<Client> {
    Crud::new()
        .title("Clients")
        .field(Field::text("id"))
        .field(Field::text("name").rules([Rule::Required]))
        .field(Field::image("secret", "logos").rules([Rule::Required]))
        .permissions(CrudPermissions::ALL)
}

/// What an app writes: a typed input receives the file, the app stores it, and the stored name goes to the CRUD.
/// (`Valid<T>` and `Request` cannot both be arguments: the handler asks the request to validate the input.)
async fn stored_name(request: &Request) -> laravel::Result<Map<String, serde_json::Value>> {
    let form = request.validate::<LogoUpload>().await?;
    let path = form.logo.store("logos").disk("public").await?;
    let mut extra = Map::new();
    extra.insert("secret".to_owned(), json!(path));

    Ok(extra)
}

async fn store(request: Request) -> laravel::Result<laravel::http::Response> {
    let extra = stored_name(&request).await?;

    crud().store_with(&request, extra).await
}

async fn update(Params(id): Params<String>, request: Request) -> laravel::Result<laravel::http::Response> {
    let extra = stored_name(&request).await?;

    crud().update_with(&request, &id, extra).await
}

fn app() -> Application {
    common::configure()
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.post("/logos", store);
                route.put("/logos/{id}", update);
                route.post("/undeclared", async |request: Request| {
                    let mut extra = Map::new();
                    extra.insert("nope".to_owned(), json!("x"));
                    crud().store_with(&request, extra).await
                });
            });
        })
        .create()
}

async fn secret_of(app: &Application, name: &str) -> String {
    app.scope(async || {
        laravel::db::table("clients")
            .filter(laravel::db::col("name").eq(name))
            .value::<String>("secret")
            .await
            .unwrap()
    })
    .await
    .expect("the name of the stored file is in the record")
}

#[laravel::test]
async fn a_typed_upload_handler_saves_the_stored_name_through_the_crud() -> laravel::Result<()> {
    let app = app();
    let disk = app
        .scope(async || storage::fake("public").expect("the disk is faked"))
        .await;
    app.scope(async || common::seed().await.expect("the dataset loads"))
        .await;

    app.post("/logos")
        .attach("logo", Attachment::fake_image("logo.png", 8, 8))
        .form([("name", "With logo")])
        .await
        .assert_redirect();
    let stored = secret_of(&app, "With logo").await;
    assert!(stored.starts_with("logos/") && stored.ends_with(".png"), "{stored}");
    app.scope(async || disk.assert_exists(&stored).await).await;

    app.put("/logos/1")
        .attach("logo", Attachment::fake_image("new.png", 8, 8))
        .form([("name", "Acme")])
        .await
        .assert_redirect();
    let replaced = secret_of(&app, "Acme").await;
    assert_ne!(replaced, "s1");
    app.scope(async || disk.assert_exists(&replaced).await).await;

    Ok(())
}

#[laravel::test]
async fn the_hook_only_writes_declared_fields_and_checks_their_rules() -> laravel::Result<()> {
    let app = common::serve_seeded(vec![("clients", crud())]).await;
    let request = app.post("/clients").form([("name", "x")]).await;
    // Without the upload, the declared rule on the file field rejects the form.
    request.assert_redirect();
    assert!(
        app.scope(async || laravel::db::table("clients")
            .filter(laravel::db::col("name").eq("x"))
            .count()
            .await
            .unwrap())
            .await
            == 0
    );

    Ok(())
}

#[laravel::test]
async fn an_extra_column_that_is_not_a_declared_field_is_refused() -> laravel::Result<()> {
    let app = app();

    app.post("/undeclared")
        .form([("name", "x"), ("secret", "s")])
        .await
        .assert_status(500);

    Ok(())
}
