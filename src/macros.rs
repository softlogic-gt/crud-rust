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
/// An optional last argument, `|route, action| { .. }`, is called with every generated route and the
/// name of its handler (`"index"`, `"create"`, `"store"`, `"data"`, `"show"`, `"edit"`, `"detail"`,
/// `"update"` for both `PUT` and `PATCH`, `"destroy"`). Use it to set the permission each route needs:
///
/// ```ignore
/// csgt_crud::crud_routes!(route, "/clients", clients, |route, action| {
///     if action == "data" {
///         route.permission(Acl::requires("catalogs.clients.index"));
///     }
/// });
/// ```
#[macro_export]
macro_rules! crud_routes {
    ($route:expr, $uri:literal, $($module:ident)::+) => {
        $crate::crud_routes!($route, $uri, $($module)::+, |_route, _action| {})
    };
    ($route:expr, $uri:literal, $($module:ident)::+, $configure:expr) => {{
        let mut configure = $crate::configurer($configure);
        configure($route.get($uri, $($module)::+::index), "index");
        configure($route.get(concat!($uri, "/create"), $($module)::+::create), "create");
        configure($route.post($uri, $($module)::+::store), "store");
        configure($route.post(concat!($uri, "/data"), $($module)::+::data), "data");
        configure($route.get(concat!($uri, "/{id}"), $($module)::+::show), "show");
        configure($route.get(concat!($uri, "/{id}/edit"), $($module)::+::edit), "edit");
        configure($route.get(concat!($uri, "/{id}/detail"), $($module)::+::detail), "detail");
        configure($route.put(concat!($uri, "/{id}"), $($module)::+::update), "update");
        configure($route.patch(concat!($uri, "/{id}"), $($module)::+::update), "update");
        configure($route.delete(concat!($uri, "/{id}"), $($module)::+::destroy), "destroy");
    }};
}

/// Gives the closure of [`crud_routes!`] its parameter types. Not part of the API.
#[doc(hidden)]
pub fn configurer(
    configure: impl FnMut(&mut laravel::routing::Route, &'static str),
) -> impl FnMut(&mut laravel::routing::Route, &'static str) {
    configure
}
