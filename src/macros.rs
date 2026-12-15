/// Defines the nine handlers of a CRUD screen in the module that calls it.
///
/// `declare` is a function that builds the screen's [`Crud`](crate::Crud) and runs on every request:
///
/// ```ignore
/// // src/http/handlers/clients.rs
/// fn crud() -> Crud<Client> {
///     Crud::new().title("Clients").field(Field::text("name"))
/// }
///
/// csgt_crud::handlers!(crud);
/// ```
///
/// The handlers are `index`, `create`, `store`, `show`, `edit`, `update`, `destroy`, `data` and `detail`.
/// They are real functions of the module, so the framework names each handler after it (which is
/// how the permission of a route is found) and `resource!(clients)` registers seven of them. Register
/// all nine with [`crud_routes!`](crate::crud_routes).
#[macro_export]
macro_rules! handlers {
    ($declare:path) => {
        pub async fn index(request: ::laravel::http::Request) -> ::laravel::Result<::laravel::http::Response> {
            $declare().index(&request).await
        }

        pub async fn create(request: ::laravel::http::Request) -> ::laravel::Result<::laravel::http::Response> {
            $declare().create(&request).await
        }

        pub async fn store(request: ::laravel::http::Request) -> ::laravel::Result<::laravel::http::Response> {
            $declare().store(&request).await
        }

        pub async fn data(request: ::laravel::http::Request) -> ::laravel::Result<::laravel::http::Response> {
            $declare().data(&request).await
        }

        pub async fn show(
            ::laravel::routing::Params(id): ::laravel::routing::Params<String>,
            request: ::laravel::http::Request,
        ) -> ::laravel::Result<::laravel::http::Response> {
            $declare().show(&request, &id).await
        }

        pub async fn edit(
            ::laravel::routing::Params(id): ::laravel::routing::Params<String>,
            request: ::laravel::http::Request,
        ) -> ::laravel::Result<::laravel::http::Response> {
            $declare().edit(&request, &id).await
        }

        pub async fn detail(
            ::laravel::routing::Params(id): ::laravel::routing::Params<String>,
            request: ::laravel::http::Request,
        ) -> ::laravel::Result<::laravel::http::Response> {
            $declare().detail(&request, &id).await
        }

        pub async fn update(
            ::laravel::routing::Params(id): ::laravel::routing::Params<String>,
            request: ::laravel::http::Request,
        ) -> ::laravel::Result<::laravel::http::Response> {
            $declare().update(&request, &id).await
        }

        pub async fn destroy(
            ::laravel::routing::Params(id): ::laravel::routing::Params<String>,
            request: ::laravel::http::Request,
        ) -> ::laravel::Result<::laravel::http::Response> {
            $declare().destroy(&request, &id).await
        }
    };
}

/// Registers the nine routes of a module made with [`handlers!`]: the seven of `resource!` and the two
/// the listing and the detail view need, `POST {uri}/data` and `GET {uri}/{id}/detail` (what PHP's
/// `ResourceRegistrar` added).
///
/// `uri` is the resource's address, such as `"/catalogs/clients"`. The routes are registered by hand
/// because `resource!` cannot be called from another macro.
///
/// ```ignore
/// pub fn routes(route: &mut Router) {
///     csgt_crud::crud_routes!(route, "/clients", clients);
/// }
/// ```
#[macro_export]
macro_rules! crud_routes {
    ($route:expr, $uri:literal, $($module:ident)::+) => {{
        $route.get($uri, $($module)::+::index);
        $route.get(concat!($uri, "/create"), $($module)::+::create);
        $route.post($uri, $($module)::+::store);
        $route.post(concat!($uri, "/data"), $($module)::+::data);
        $route.get(concat!($uri, "/{id}"), $($module)::+::show);
        $route.get(concat!($uri, "/{id}/edit"), $($module)::+::edit);
        $route.get(concat!($uri, "/{id}/detail"), $($module)::+::detail);
        $route.put(concat!($uri, "/{id}"), $($module)::+::update);
        $route.patch(concat!($uri, "/{id}"), $($module)::+::update);
        $route.delete(concat!($uri, "/{id}"), $($module)::+::destroy);
    }};
}
