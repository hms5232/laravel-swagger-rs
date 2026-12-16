mod common;

use laravel::testing::prelude::*;

#[laravel::test]
async fn disabled() {
    let app = common::TestApp::default()
        .envs(vec![("LARAVEL_SWAGGER_UI_ENABLED", "false")])
        .create();

    let response = app.get("/swagger").await;
    response.assert_status(404);
}

#[laravel::test]
async fn default_route() {
    let app = common::TestApp::default().create();
    let response = app.get("/swagger").await;
    response.assert_status(200);
    response.assert_see("SwaggerUIBundle");
}

#[laravel::test]
async fn custom_route() {
    let app = common::TestApp::default()
        .envs(vec![("LARAVEL_SWAGGER_UI_PATH", "swagger-ui")])
        .create();
    let response = app.get("/swagger").await;
    response.assert_status(404);
    let response = app.get("/swagger-ui").await;
    response.assert_status(200);
    response.assert_see("SwaggerUIBundle");
}

#[laravel::test]
async fn custom_index_file() {
    let app = common::TestApp::default()
        .envs(vec![("LARAVEL_SWAGGER_INDEX", "index.yaml")])
        .create();
    let folder = &app
        .config()
        .section::<laravel_swagger::SwaggerConfig>()
        .folder;
    // rename openapi.yaml to index.yaml
    let default_index = folder.clone().join("openapi.yaml");
    let custom_index = folder.clone().join("index.yaml");
    std::fs::rename(default_index.clone(), custom_index.clone()).expect("failed to rename");
    assert!(std::fs::exists(&custom_index).unwrap());
    assert!(!std::fs::exists(&default_index).unwrap());

    let response = app.get("/swagger").await;
    response.assert_status(200);
    response.assert_see("SwaggerUIBundle");
    response.assert_see("index.yaml");
    response.assert_dont_see("openapi.yaml");

    std::fs::rename(custom_index, default_index).expect("failed to rename back");
}

#[laravel::test]
async fn specify_version() {
    let app = common::TestApp::default()
        .envs(vec![("LARAVEL_SWAGGER_UI_VERSION", "5.36.0")])
        .create();

    let response = app.get("/swagger").await;
    response.assert_status(200);
    response.assert_see("SwaggerUIBundle");
    response.assert_see("swagger-ui-dist@5.36.0");
}

#[laravel::test]
async fn custom_file_domain() {
    let app = common::TestApp::default()
        .envs(vec![(
            "LARAVEL_SWAGGER_FILE_URL",
            "http://laravel-swagger.hhming.moe",
        )])
        .create();
    let response = app.get("/swagger").await;
    response.assert_status(200);
    response.assert_see("http://laravel-swagger.hhming.moe");
}

#[laravel::test]
async fn default_title() {
    let app = common::TestApp::default().create();
    let response = app.get("/swagger").await;
    response.assert_status(200);
    response.assert_see(" - SwaggerUI</title>");
}

#[laravel::test]
async fn custom_title() {
    let app = common::TestApp::default()
        .envs(vec![("LARAVEL_SWAGGER_UI_TITLE", "Laravel Rust")])
        .create();
    let response = app.get("/swagger").await;
    response.assert_status(200);
    response.assert_see("<title>Laravel Rust</title>");
}
