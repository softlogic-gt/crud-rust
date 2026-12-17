use laravel::config::Section;

/// Settings of the package, read from the environment.
#[derive(Debug, Clone, Section)]
pub struct CrudConfig {
    /// The language of the pages and messages: `en` or `es`.
    #[env("CRUD_LOCALE", default = "en")]
    pub locale: String,

    /// The template the pages extend unless a CRUD sets its own with `layout`.
    #[env("CRUD_LAYOUT", default = "layouts.app")]
    pub layout: String,

    /// The part of a handler's path that the module name leaves out.
    #[env("CRUD_HANDLER_PREFIX", default = "app::http::handlers::")]
    pub handler_prefix: String,
}
