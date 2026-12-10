use crate::SwaggerConfig;
use laravel::view::{View, view};
use serde::Serialize;

/// Data for the Swagger UI page.
#[derive(Serialize)]
struct UiData {
    /// version
    ver: String,
    title: Option<String>,
    /// URL of OpenAPI file.
    spec_url: String,
}

/// `GET /swagger`: the Swagger UI page.
pub async fn ui() -> View {
    let config = laravel::config();
    let swagger_config = config.section::<SwaggerConfig>();
    view(
        "swagger::ui",
        UiData {
            ver: swagger_config.ui_version.clone(),
            title: swagger_config.ui_title.clone(),
            spec_url: crate::config::spec_index_url(&swagger_config),
        },
    )
}
