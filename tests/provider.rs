mod common;

use laravel::testing::prelude::*;

// The framework creates and boots the application (with this package's provider) for the test.
#[laravel::test(app = common::create)]
async fn the_application_boots_with_the_package_installed(app: Application) {
    app.get("/__csgt_probe_missing").await.assert_not_found();
}
