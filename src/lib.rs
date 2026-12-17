//! Declarative CRUD screens for CSGT apps: listing, filters, forms and validation on Laravel for Rust.

mod actions;
mod breadcrumb;
mod commands;
mod config;
mod crud;
mod error;
mod field;
mod labels;
mod listing;
mod macros;
mod permissions;
mod relation;
mod rules;

use std::sync::Arc;

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

pub use self::actions::INDEX_MEDIA_TYPE;
pub use self::breadcrumb::Crumb;
pub use self::commands::{make_crud, publish};
pub use self::config::CrudConfig;
pub use self::crud::{Crud, Direction, ExtraAction, ExtraButton};
pub use self::error::CrudError;
pub use self::field::{Field, FieldType, FilterColumn};
pub use self::labels::Labels;
pub use self::listing::{RowOptions, RowView};
#[doc(hidden)]
pub use self::macros::configurer;
pub use self::permissions::{AllowAll, CrudPermissions, Permissions, ReadOnly};
pub use self::relation::Relation;
pub use self::rules::{Errors, Rule};

/// Registers the package in an application: `providers.add(csgt_crud::CrudServiceProvider)`.
pub struct CrudServiceProvider;

impl ServiceProvider for CrudServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        app.views().namespace("csgtcrud", laravel::embed!("resources/views"));
        app.singleton_as(async |_| Ok(Arc::new(ReadOnly) as Arc<dyn Permissions>));
    }
}
