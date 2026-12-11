use crate::SwaggerConfig;
use laravel::http::File;
use laravel::prelude::{Params, data};
use laravel::view::{View, view};
use std::path::{Component, Path};

/// `GET /swagger`: the Swagger UI page.
pub async fn ui() -> View {
    let config = laravel::config();
    let swagger_config = config.section::<SwaggerConfig>();
    view(
        "swagger::ui",
        data! {
            ver => swagger_config.ui_version.clone(),
            title => swagger_config.ui_title.clone(),
            spec_url => crate::config::spec_index_url(&swagger_config),
        },
    )
}

/// `GET /swagger-editor`: the Swagger Editor page.
pub async fn editor() -> View {
    let config = laravel::config();
    let swagger_config = config.section::<SwaggerConfig>();
    let version = semver::Version::parse(&swagger_config.editor_version)
        .unwrap_or_else(|_err| semver::Version::new(5, 0, 3));
    let data = data! {
            ver => version.to_string(),
            title => swagger_config.editor_title.clone(),
            spec_url => crate::config::spec_index_url(&swagger_config),
            monaco_override_get_worker => swagger_config.editor_monaco_override_get_worker,
    };
    let view_name = if version.ge(&semver::Version::parse("5.0.0-alpha.0").unwrap()) {
        "swagger::editor-monaco"
    } else {
        "swagger::editor"
    };

    view(view_name, data)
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
