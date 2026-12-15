mod common;

use laravel::testing::prelude::*;

/// The files the commands write go to a scratch application directory.
fn scratch() -> std::path::PathBuf {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let next = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let directory = std::env::temp_dir().join(format!("csgt-crud-{}-{next}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();

    directory
}

#[laravel::test]
async fn make_crud_writes_a_handler_module_and_refuses_to_overwrite_it() -> laravel::Result<()> {
    let base = scratch();
    let app = common::configure()
        .with_envs([("APP_BASE_PATH", base.to_str().unwrap())])
        .create();

    app.command("make:crud catalogs/clients").await.assert_successful();
    let written = std::fs::read_to_string(base.join("src/http/handlers/catalogs/clients.rs")).unwrap();
    assert!(written.contains("fn crud() -> Crud<Client>"));
    assert!(written.contains("csgt_crud::handlers!(crud);"));

    app.command("make:crud catalogs/clients").await.assert_exit_code(1);
    app.command("make:crud catalogs/clients --force --model Customer")
        .await
        .assert_successful();
    assert!(
        std::fs::read_to_string(base.join("src/http/handlers/catalogs/clients.rs"))
            .unwrap()
            .contains("Crud<Customer>")
    );
    app.command("make:crud ../Evil").await.assert_exit_code(1);

    std::fs::remove_dir_all(base).ok();
    Ok(())
}

#[laravel::test]
async fn crud_publish_copies_the_vue_components() -> laravel::Result<()> {
    let base = scratch();
    let app = common::configure()
        .with_envs([("APP_BASE_PATH", base.to_str().unwrap())])
        .create();

    app.command("crud:publish").await.assert_successful();
    let published = base.join("resources/js/vendor/csgt-crud");
    assert_eq!(
        std::fs::read_to_string(published.join("CrudIndex.vue")).unwrap(),
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/resources/js/CrudIndex.vue")).unwrap()
    );
    assert!(published.join("CrudForm.vue").exists());

    std::fs::write(published.join("CrudForm.vue"), "mine").unwrap();
    app.command("crud:publish").await.assert_successful();
    assert_eq!(std::fs::read_to_string(published.join("CrudForm.vue")).unwrap(), "mine");
    app.command("crud:publish --force").await.assert_successful();
    assert_ne!(std::fs::read_to_string(published.join("CrudForm.vue")).unwrap(), "mine");

    std::fs::remove_dir_all(base).ok();
    Ok(())
}
