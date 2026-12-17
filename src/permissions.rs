use async_trait::async_trait;
use laravel::container::Inject;
use laravel::http::Request;
use serde::Serialize;

/// What the logged-in user may do in a CRUD besides listing it. `edit` follows `update` and `store` follows `create`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct CrudPermissions {
    pub create: bool,
    pub update: bool,
    pub destroy: bool,
}

impl CrudPermissions {
    pub const ALL: Self = Self {
        create: true,
        update: true,
        destroy: true,
    };
    pub const NONE: Self = Self {
        create: false,
        update: false,
        destroy: false,
    };
}

/// Who may create, update and destroy in a module such as `catalogs.clients`.
///
/// The listing asks it for the buttons it shows. It is a contract so that an access-control
/// package can provide the answer: bind your implementation in the container with
/// `app.singleton_as(async |_| Ok(Arc::new(Mine) as Arc<dyn Permissions>))`, after this package's provider.
/// Without one, nothing can be created, changed or deleted ([`ReadOnly`]), which is what PHP's default did by hiding
/// every button; reading stays open because route access is the job of your middleware. Apps without an
/// access-control package opt in to [`AllowAll`] the same way.
#[async_trait]
pub trait Permissions: Send + Sync {
    /// The permissions of the user of `request` in `module`.
    ///
    /// # Errors
    ///
    /// Fails when the permissions can't be read, which answers the request with that error.
    async fn crud(&self, request: &Request, module: &str) -> laravel::Result<CrudPermissions>;
}

/// Opt-in [`Permissions`]: everyone may do everything.
pub struct AllowAll;

#[async_trait]
impl Permissions for AllowAll {
    async fn crud(&self, _request: &Request, _module: &str) -> laravel::Result<CrudPermissions> {
        Ok(CrudPermissions::ALL)
    }
}

pub(crate) async fn resolve() -> laravel::Result<Inject<dyn Permissions>> {
    laravel::resolve::<dyn Permissions>().await
}

/// The default [`Permissions`]: nobody may create, update or destroy.
pub struct ReadOnly;

#[async_trait]
impl Permissions for ReadOnly {
    async fn crud(&self, _request: &Request, _module: &str) -> laravel::Result<CrudPermissions> {
        Ok(CrudPermissions::NONE)
    }
}
