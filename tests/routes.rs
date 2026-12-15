mod common;

use csgt_crud::{Crud, CrudPermissions, Field};
use laravel::routing::Router;
use laravel::testing::prelude::*;

use common::Client;

mod handlers {
    pub mod locked {
        use csgt_crud::{Crud, Field};

        use crate::Client;

        fn crud() -> Crud<Client> {
            Crud::new().title("Locked").field(Field::text("name"))
        }

        csgt_crud::handlers!(crud);
    }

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

fn routes(route: &mut Router) {
    use handlers::{clients, locked};

    csgt_crud::crud_routes!(route, "/clients", clients);
    csgt_crud::crud_routes!(route, "/locked", locked);
}

#[laravel::test]
async fn crud_routes_register_the_nine_routes_of_a_module() -> laravel::Result<()> {
    let app = common::configure()
        .with_envs([("CRUD_HANDLER_PREFIX", "routes::handlers::")])
        .with_routing(|routing, _| {
            routing.web(routes);
        })
        .create();
    app.scope(async || common::seed().await.expect("the dataset loads"))
        .await;

    app.get("/clients").await.assert_ok();
    app.get("/clients/create").await.assert_ok();
    app.get("/clients/1/edit").await.assert_ok();
    app.get("/clients/1/detail").await.assert_ok();
    app.get("/clients/1").await.assert_ok();
    app.post("/clients/data")
        .json(serde_json::json!({ "draw": 1 }))
        .await
        .assert_ok()
        .assert_json(serde_json::json!({ "recordsTotal": 7 }));
    app.delete("/clients/1").await.assert_redirect_to("/clients");

    Ok(())
}

#[laravel::test]
async fn the_module_name_comes_from_the_handler_path() -> laravel::Result<()> {
    // `ByModule` (tests/common) locks the module named `handlers::locked`... without the prefix.
    let app = common::configure()
        .with_envs([("CRUD_HANDLER_PREFIX", "routes::handlers::")])
        .with_routing(|routing, _| {
            routing.web(routes);
        })
        .create();

    app.get("/locked/create").await.assert_status(403);
    app.get("/clients/create").await.assert_ok();

    Ok(())
}

#[allow(dead_code)]
fn unused(_: Crud<Client>, _: CrudPermissions, _: Field) {}
