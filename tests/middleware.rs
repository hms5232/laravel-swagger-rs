use laravel::http::{Next, Request, Response, middleware};
use laravel::testing::prelude::*;

mod common;

/// A middleware that adds a header to the response
#[middleware]
async fn test(request: Request, next: Next) -> Response {
    let response = next.run(request).await;
    response.with_header("X-Test", "true")
}

#[laravel::test]
async fn ui() {
    // Assert middleware is applied to Swagger UI
    let app = common::TestApp::default().middleware(test).create();
    let response = app.get("/swagger").await;
    response.assert_status(200);
    response.assert_header("X-Test", "true");

    // Assert middleware is not applied to Swagger UI when middleware is not set
    let app = common::TestApp::default().create();
    let response = app.get("/swagger").await;
    response.assert_status(200);
    response.assert_header_missing("X-Test");
}

#[laravel::test]
async fn editor() {
    // Assert middleware is applied to Swagger Editor
    let app = common::TestApp::default().middleware(test).create();
    let response = app.get("/swagger-editor").await;
    response.assert_status(200);
    response.assert_header("X-Test", "true");

    // Assert middleware is not applied to Swagger Editor when middleware is not set
    let app = common::TestApp::default().create();
    let response = app.get("/swagger-editor").await;
    response.assert_status(200);
    response.assert_header_missing("X-Test");
}

#[laravel::test]
async fn file() {
    // Assert middleware is applied to Swagger file
    let app = common::TestApp::default().middleware(test).create();
    let response = app.get("/swagger-docs/openapi.yaml").await;
    response.assert_status(200);
    response.assert_header("X-Test", "true");
    let response = app.get("/swagger-docs/sub_folder/editor.yaml").await;
    response.assert_status(200);
    response.assert_header("X-Test", "true");

    // Assert middleware is not applied to Swagger file when middleware is not set
    let app = common::TestApp::default().create();
    let response = app.get("/swagger-docs/openapi.yaml").await;
    response.assert_status(200);
    response.assert_header_missing("X-Test");
    let response = app.get("/swagger-docs/sub_folder/editor.yaml").await;
    response.assert_status(200);
    response.assert_header_missing("X-Test");
}
