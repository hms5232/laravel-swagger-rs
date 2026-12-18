mod common;

use common::TestApp;
use laravel::testing::prelude::*;

#[laravel::test]
async fn path_traversal() {
    let app = TestApp::default().create();
    let response = app.get("/swagger-docs/../../../../../../etc/passwd").await;
    response.assert_status(404);
    let response = app.get("/swagger-docs/../common/mod.rs").await;
    response.assert_status(404);
    let response = app.get("/swagger-docs/../../Cargo.toml").await;
    response.assert_status(404);
    let response = app.get("/swagger-docs/sub_folder%2feditor.yaml").await;
    response.assert_status(200);
    let response = app.get("/swagger-docs/..%2f..%2fCargo.toml").await;
    response.assert_status(404);
    let response = app.get("/swagger-docs/%2e%2e/%2e%2e/Cargo.toml").await;
    response.assert_status(404);
}

#[laravel::test]
async fn content() {
    let app = TestApp::default().create();
    let response = app.get("/swagger-docs/openapi.yaml").await;
    response.assert_status(200);
    let body = response.text();
    let content = body.trim().as_bytes();
    let file = &app
        .config()
        .section::<laravel_swagger::SwaggerConfig>()
        .folder
        .join("openapi.yaml");
    let file_bytes = std::fs::read(file).unwrap();
    assert_eq!(content, file_bytes.trim_ascii_end());
}

#[laravel::test]
async fn sub_folder() {
    let app = TestApp::default().create();
    let response = app.get("/swagger-docs/openapi.yaml").await;
    response.assert_status(200);
    response.assert_see("$ref: \"sub_folder/editor.yaml\"");
    let response = app.get("/swagger-docs/sub_folder/editor.yaml").await;
    response.assert_status(200);
    let body = response.text();
    let content = body.trim().as_bytes();
    let file = &app
        .config()
        .section::<laravel_swagger::SwaggerConfig>()
        .folder
        .join("sub_folder")
        .join("editor.yaml");
    let file_bytes = std::fs::read(file).unwrap();
    assert_eq!(content, file_bytes.trim_ascii_end());
}
