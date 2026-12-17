#![allow(dead_code)]

use std::path::PathBuf;
use std::sync::Arc;

use csgt_crud::{Crud, CrudServiceProvider, Field, Relation};
use laravel::foundation::ApplicationBuilder;
use laravel::http::Request;
use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::routing::Params;
use laravel::testing::prelude::*;
use laravel::time::civil;
use serde_json::Value;

laravel::db::migrations!(fn app_migrations = "tests/database/migrations");

#[model]
pub struct Country {
    pub id: u64,
    pub name: String,
}

#[model]
pub struct Tag {
    pub id: u64,
    pub name: String,
}

#[model]
pub struct Client {
    pub id: u64,
    pub name: String,
    pub country_id: Option<u64>,
    pub active: bool,
    pub balance: Decimal,
    pub opens_at: Option<civil::Time>,
    pub registered_at: Option<civil::DateTime>,
    pub born_on: Option<civil::Date>,
    pub secret: Option<String>,
    pub notes: Option<String>,
}

/// The layout the pages extend in tests: `CRUD_LAYOUT=test::layouts.app`.
struct TestViews(bool);

impl laravel::foundation::ServiceProvider for TestViews {
    fn register(&self, app: &mut laravel::container::Registrar) {
        app.views().namespace("test", laravel::embed!("tests/resources/views"));
        if self.0 {
            app.singleton_as(async |_| Ok(Arc::new(ByModule) as Arc<dyn csgt_crud::Permissions>));
        }
    }
}

/// A [`Permissions`](csgt_crud::Permissions) that answers by module name, as an access-control package would.
struct ByModule;

#[async_trait::async_trait]
impl csgt_crud::Permissions for ByModule {
    async fn crud(&self, _request: &Request, module: &str) -> laravel::Result<csgt_crud::CrudPermissions> {
        Ok(match module {
            "locked" => csgt_crud::CrudPermissions::NONE,
            "readonly" => csgt_crud::CrudPermissions {
                create: false,
                update: true,
                destroy: false,
            },
            _ => csgt_crud::CrudPermissions::ALL,
        })
    }
}

/// An application with this package installed and the dataset's tables, on a fresh MySQL database.
pub fn configure() -> ApplicationBuilder {
    configure_with(true)
}

/// [`configure`], with or without the test `Permissions` (without, the package's default applies).
pub fn configure_with(by_module: bool) -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(CrudServiceProvider);
            providers.add(TestViews(by_module));
        })
        .with_envs([("CRUD_LOCALE", "en"), ("CRUD_LAYOUT", "test::layouts.app")])
        .with_migrations(app_migrations())
        .refresh_database()
}

pub fn create() -> Application {
    configure().create()
}

/// An application whose routes run the CRUDs given by name: each `name` gets the nine routes of a
/// resource with `data` and `detail` under `/{name}`, as the handlers of a real screen do.
pub fn serve(cruds: Vec<(&'static str, Crud<Client>)>) -> Application {
    serve_with(configure(), cruds)
}

pub fn serve_with(builder: ApplicationBuilder, cruds: Vec<(&'static str, Crud<Client>)>) -> Application {
    builder
        .with_routing(move |routing, _| {
            routing.web(|route| {
                for (name, crud) in cruds {
                    let crud = Arc::new(crud);
                    let base = format!("/{name}");
                    let one = format!("/{name}/{{client}}");

                    let this = crud.clone();
                    route.get(&base, async move |request: Request| this.index(&request).await);
                    let this = crud.clone();
                    route.get(&format!("{base}/create"), async move |request: Request| {
                        this.create(&request).await
                    });
                    let this = crud.clone();
                    route.post(&base, async move |request: Request| this.store(&request).await);
                    let this = crud.clone();
                    route.post(&format!("{base}/data"), async move |request: Request| {
                        this.data(&request).await
                    });
                    let this = crud.clone();
                    route.get(&one, async move |Params(id): Params<String>, request: Request| {
                        this.show(&request, &id).await
                    });
                    let this = crud.clone();
                    route.get(
                        &format!("{one}/edit"),
                        async move |Params(id): Params<String>, request: Request| this.edit(&request, &id).await,
                    );
                    let this = crud.clone();
                    route.get(
                        &format!("{one}/detail"),
                        async move |Params(id): Params<String>, request: Request| this.detail(&request, &id).await,
                    );
                    let this = crud.clone();
                    route.put(&one, async move |Params(id): Params<String>, request: Request| {
                        this.update(&request, &id).await
                    });
                    let this = crud;
                    route.delete(&one, async move |Params(id): Params<String>, request: Request| {
                        this.destroy(&request, &id).await
                    });
                }
            });
        })
        .create()
}

/// [`serve`] with the dataset loaded.
pub async fn serve_seeded(cruds: Vec<(&'static str, Crud<Client>)>) -> Application {
    let app = serve(cruds);
    app.scope(async || seed().await.expect("the dataset loads")).await;

    app
}

/// The dataset `parity/lib.php` loads (`parity_dataset`), so the fixtures apply to it.
pub async fn seed() -> laravel::Result<()> {
    use laravel::db::query;

    query!("INSERT INTO countries (id, name) VALUES (1, 'Guatemala'), (2, 'Mexico'), (3, 'Belize')")
        .insert()
        .await?;
    query!("INSERT INTO tags (id, name) VALUES (1, 'vip'), (2, 'new'), (3, 'late')")
        .insert()
        .await?;
    query!(
        "INSERT INTO clients (id, name, country_id, active, balance, opens_at, registered_at, born_on, secret) VALUES
         (1, 'Acme', 1, 1, '100.50', '08:00:00', '2026-01-05 10:00:00', '1990-03-04', 's1'),
         (2, 'Beta Corp', 2, 0, '0.00', NULL, '2026-02-10 12:30:00', NULL, NULL),
         (3, 'Cielo', 1, 1, '2500.00', '09:30:00', NULL, '1985-12-31', 's3'),
         (4, 'Delta', NULL, 1, '10.00', NULL, '2026-03-01 00:00:00', NULL, NULL),
         (5, 'Eco {{{{ x }}}}', 3, 1, '5.25', NULL, '2026-03-02 08:15:00', NULL, NULL),
         (6, 'Fenix', 2, 0, '75.00', NULL, '2026-03-03 23:59:59', NULL, NULL),
         (7, 'Gamma', 1, 1, '1.00', NULL, '2026-03-04 01:02:03', NULL, NULL)"
    )
    .insert()
    .await?;
    query!("INSERT INTO client_tag (client_id, tag_id) VALUES (1, 1), (1, 2), (2, 3), (3, 1), (3, 2), (3, 3)")
        .insert()
        .await?;

    Ok(())
}

/// The fields a typical clients screen declares (`parity_declare_clients` in `parity/lib.php`).
pub fn clients() -> Crud<Client> {
    Crud::new()
        .title("Clients")
        .relation("country", Relation::belongs_to("countries", "country_id", "id"))
        .field(Field::text("id").label("Id"))
        .field(Field::text("name").label("Name"))
        .field(Field::text("country.name AS country_name").label("Country"))
        .field(
            Field::multi(
                "tags",
                Relation::belongs_to_many("tags", "client_tag", "client_id", "tag_id"),
            )
            .label("Tags"),
        )
        .field(
            Field::text("CONCAT(name, id) AS composed")
                .label("Composed")
                .editable(false),
        )
        .field(Field::boolean("active").label("Active"))
        .field(Field::numeric("balance").label("Balance").decimals(2))
        .field(Field::datetime("registered_at").label("Created").editable(false))
}

/// The `output` that `parity/run.sh` recorded from the PHP package for this case.
pub fn fixture(case: &str) -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("parity/fixtures/{case}.json"));
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("missing fixture {}: {error}. Run parity/run.sh", path.display()));
    let mut fixture: Value = serde_json::from_str(&text).expect("fixture is valid JSON");

    fixture["output"].take()
}

/// The CRUD `parity/cases/persistence.php` declares.
pub fn forms() -> Crud<Client> {
    use csgt_crud::Rule;

    Crud::new()
        .title("Clients")
        .field(Field::text("id"))
        .field(Field::text("name").rules([Rule::Required, Rule::Max(20.0)]))
        .field(Field::combobox(
            "country_id",
            [(1, "Guatemala"), (2, "Mexico"), (3, "Belize")],
        ))
        .field(Field::multi(
            "tags",
            Relation::belongs_to_many("tags", "client_tag", "client_id", "tag_id"),
        ))
        .field(Field::numeric("balance").rules([Rule::Nullable, Rule::Numeric, Rule::Min(0.0)]))
        .field(Field::boolean("active"))
        .field(Field::date("born_on"))
        .field(Field::datetime("registered_at"))
        .field(Field::textarea("notes"))
        .hidden("secret", "set-by-hidden")
        .ignore_field("ignored")
}

/// The value of a `:name='...'` prop of the page, parsed.
pub fn props(html: &str, name: &str) -> Value {
    let start = html.find(&format!("{name}='")).expect("the prop is in the page") + name.len() + 2;
    let end = html[start..].find('\'').expect("the prop closes") + start;

    serde_json::from_str(&html[start..end]).expect("the prop is JSON")
}
