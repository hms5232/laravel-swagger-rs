use crate::SwaggerConfig;
use laravel::http::File;
use laravel::prelude::Params;
use laravel::view::{View, view};
use serde::Serialize;
use std::path::{Component, Path};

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

/// `GET /swagger-doc/{*path}`: an OpenAPI file from the storage folder.
pub async fn file(Params(path): Params<String>) -> laravel::Result<File> {
    let requested = Path::new(&path);

    // check path
    if !requested
        .components()
        .all(|c| matches!(c, Component::Normal(_)))
    {
        return Err(laravel::abort(404));
    }

    let config = laravel::config();
    let swagger = config.section::<SwaggerConfig>();
    let dir = config.app.storage_path(&swagger.folder);

    Ok(File::new(dir.join(requested)))
}
