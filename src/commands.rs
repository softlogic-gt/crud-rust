//! `make:crud` and `crud:publish`.

use std::fs;
use std::path::{Path, PathBuf};

use laravel::console::{Console, command};

/// The Vue components the package ships, as the app compiles them.
pub(crate) const ASSETS: [(&str, &str); 2] = [
    ("CrudIndex.vue", include_str!("../resources/js/CrudIndex.vue")),
    ("CrudForm.vue", include_str!("../resources/js/CrudForm.vue")),
];

/// Where `crud:publish` writes, relative to the application.
pub(crate) const PUBLISH_DIR: &str = "resources/js/vendor/csgt-crud";

/// The handler module `make:crud` writes for a model.
pub(crate) fn stub(model: &str) -> String {
    format!(
        r#"use csgt_crud::{{Crud, Field}};

use crate::models::{model};

/// The declaration of the screen. It runs on every request, so it may read the database.
fn crud() -> Crud<{model}> {{
    Crud::new()
        .title("{model}")
        .field(Field::text("id").label("Id"))
        // .field(Field::text("name").label("Name").rules([Rule::Required, Rule::Max(40.0)]))
        // .field(Field::combobox("group_id", [(1, "One")]).label("Group"))
        // .field(Field::multi("tags", Relation::belongs_to_many("tags", "model_tag", "model_id", "tag_id")))
        // .relation("group", Relation::belongs_to("groups", "group_id", "id"))
        // .hidden("client_id", 1)
        // .extra_button(ExtraButton::new("/module/{{id}}/report").title("Report"))
}}

csgt_crud::handlers!(crud);
"#
    )
}

/// `catalogs/clients` or `catalogs::clients` as the path of the module's file under `base`.
pub(crate) fn target(base: &Path, name: &str) -> Option<PathBuf> {
    let segments: Vec<&str> = name.split(['/', ':']).filter(|segment| !segment.is_empty()).collect();
    let valid = |segment: &&str| {
        segment.chars().next().is_some_and(|first| first.is_ascii_lowercase())
            && segment
                .chars()
                .all(|character| character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_')
    };
    if segments.is_empty() || !segments.iter().all(valid) {
        return None;
    }
    let mut path = base.join("src/http/handlers");
    path.extend(&segments);
    path.set_extension("rs");

    Some(path)
}

/// The model's name for a module: `clients` is `Client`.
pub(crate) fn model_name(name: &str) -> String {
    let module = name.rsplit(['/', ':']).next().unwrap_or(name);
    let singular = module
        .strip_suffix('s')
        .filter(|stem| !stem.is_empty())
        .unwrap_or(module);

    singular
        .split('_')
        .filter_map(|word| {
            word.chars()
                .next()
                .map(|first| first.to_ascii_uppercase().to_string() + &word[1..])
        })
        .collect()
}

/// Write the handler module of a CRUD screen.
///
/// `name` is the module's path under `src/http/handlers`, such as `catalogs/clients`.
#[command("make:crud")]
pub async fn make_crud(
    /// The module's path under `src/http/handlers`, such as `catalogs/clients`.
    name: String,
    /// The model the screen is for, in `crate::models`. By default the module's name, singular.
    #[arg(long)]
    model: Option<String>,
    /// Replace the file if it exists.
    #[arg(long)]
    force: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let base = laravel::config().app.base_path.clone();
    let Some(path) = target(&base, &name) else {
        console.error("The name must be lowercase words joined by `/`, such as `catalogs/clients`.");

        return Ok(1);
    };
    if path.exists() && !force {
        console.error(format!(
            "{} already exists. Pass --force to replace it.",
            path.display()
        ));

        return Ok(1);
    }

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, stub(&model.unwrap_or_else(|| model_name(&name))))?;

    console.success(format!("Wrote {}.", path.display()));
    console.info(
        "Declare the module (`pub mod ...;`) and register it: `csgt_crud::crud_routes!(route, \"/uri\", module);`.",
    );

    Ok(0)
}

/// Copy the Vue components (`CrudIndex.vue`, `CrudForm.vue`) into `resources/js/vendor/csgt-crud`.
#[command("crud:publish")]
pub async fn publish(
    /// Replace the files if they exist.
    #[arg(long)]
    force: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let directory = laravel::config().app.base_path.join(PUBLISH_DIR);
    fs::create_dir_all(&directory)?;

    for (file, source) in ASSETS {
        let path = directory.join(file);
        if path.exists() && !force {
            console.warn(format!("{} exists; skipped (--force replaces it).", path.display()));
            continue;
        }
        fs::write(&path, source)?;
        console.success(format!("Wrote {}.", path.display()));
    }
    console.info("Register them in resources/js/app.js: app.component('crud-index', CrudIndex); app.component('crud-form', CrudForm);");

    Ok(0)
}
