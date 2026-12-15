mod common;

use csgt_crud::{AllowAll, INDEX_MEDIA_TYPE, Permissions};
use laravel::testing::prelude::*;
use serde_json::Value;
use std::sync::Arc;

#[laravel::test]
async fn without_configuration_writing_is_denied_and_reading_is_allowed() -> laravel::Result<()> {
    let app = common::serve_with(common::configure_with(false), vec![("clients", common::forms())]);
    app.scope(async || common::seed().await.expect("the dataset loads"))
        .await;

    let schema: Value = app.get("/clients").header("accept", INDEX_MEDIA_TYPE).await.json();
    assert_eq!(
        (
            schema["createUrl"].is_null(),
            schema["editUrl"].is_null(),
            schema["deleteUrl"].is_null()
        ),
        (true, true, true)
    );

    app.post("/clients").form([("name", "x")]).await.assert_status(403);
    app.put("/clients/1").form([("name", "x")]).await.assert_status(403);
    app.delete("/clients/1").await.assert_status(403);
    app.get("/clients/create").await.assert_status(403);
    app.get("/clients").await.assert_ok();
    app.post("/clients/data")
        .json(serde_json::json!({ "draw": 1 }))
        .await
        .assert_ok();
    app.get("/clients/1/detail").await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn allow_all_is_an_explicit_opt_in() -> laravel::Result<()> {
    struct OptIn;
    impl laravel::foundation::ServiceProvider for OptIn {
        fn register(&self, app: &mut laravel::container::Registrar) {
            app.singleton_as(async |_| Ok(Arc::new(AllowAll) as Arc<dyn Permissions>));
        }
    }
    let builder = common::configure_with(false).with_providers(|providers| {
        providers.add(OptIn);
    });
    let app = common::serve_with(builder, vec![("clients", common::forms())]);
    app.scope(async || common::seed().await.expect("the dataset loads"))
        .await;

    app.post("/clients").form([("name", "x")]).await.assert_redirect();
    Ok(())
}
