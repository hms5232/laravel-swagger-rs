mod common;

use laravel::testing::prelude::*;
use std::path::PathBuf;

#[laravel::test]
async fn default_route() {
    let app = common::TestApp::default().create();
    let response = app.get("/swagger-docs/openapi.yaml").await;
    response.assert_ok();
}

/// Test disabled behavior
#[laravel::test]
async fn disabled() {
    let app = common::TestApp::new().disable().create();
    // each path should return 404
    let response = app.get("/swagger-docs/openapi.yaml").await;
    response.assert_status(404);
    let response = app.get("/swagger").await;
    response.assert_status(404);
    let response = app.get("/swagger-editor").await;
    response.assert_status(404);
}

#[laravel::test]
async fn custom_doc_path() {
    let app = common::TestApp::default()
        .envs(vec![("LARAVEL_SWAGGER_DOC_PATH", "docs")])
        .create();
    dbg!(&app.config().section::<laravel_swagger::SwaggerConfig>());
    assert_eq!(
        "docs",
        app.config()
            .section::<laravel_swagger::SwaggerConfig>()
            .doc_path
    );

    // default path should not exist
    let response = app.get("/swagger-docs/openapi.yaml").await;
    response.assert_status(404);
    // custom path should exist
    let response = app.get("/docs/openapi.yaml").await;
    response.assert_ok();
}

/// Test default folder works.
/// The custom folder feature is tested in [`common::create_with_envs`]
#[laravel::test]
async fn default_folder() {
    let app = common::TestApp::new().create();
    let default = PathBuf::from("swagger");
    let custom = PathBuf::from("openapi");
    assert_eq!(
        default,
        app.config()
            .section::<laravel_swagger::SwaggerConfig>()
            .folder
    );
    common::copy_fixtures(&app, Some(default.clone()));
    assert!(!std::fs::exists(common::storage_path(&app, custom.clone())).unwrap_or(true));
    assert!(std::fs::exists(common::storage_path(&app, default.clone())).unwrap_or(false));
    common::clean_fixtures(&app, Some(default.clone()));
}
