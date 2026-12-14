use laravel::config::Section;
use std::path::PathBuf;

/// Swagger Editor switched to Monaco since v5.0.0-alpha.0
pub const MONACO_EDITOR_MAJOR: u64 = 5;

/// Configuration for the Laravel Swagger package.
#[derive(Clone, Debug, Section)]
pub struct SwaggerConfig {
    /// Laravel Swagger Switch
    ///
    /// This option may be used to disable swagger.
    #[env("LARAVEL_SWAGGER_ENABLED", default = false)]
    pub enabled: bool,

    /// Laravel Swagger OpenAPI URL
    ///
    /// This is the URL for OpenAPI files.
    /// Laravel Swagger will use this when access files in UI/Editor.
    /// This is useful if you have multi domain or don't
    /// want to use current host for the file.
    ///
    /// When unset, the URL follows the current request's host:
    /// ```text
    /// <current_host>/swagger-doc/<filename|path_to_file>
    /// ```
    #[env("LARAVEL_SWAGGER_FILE_URL")]
    pub file_url: Option<String>,

    /// Laravel Swagger Public Path Prefix of Files
    ///
    /// This is the URL prefix where OpenAPI files storage.
    /// Laravel Swagger will be accessible from. Feel free to change this path
    /// to anything you like.
    ///
    /// Default is `swagger-docs`, that will make a route:
    /// ```text
    /// <file_url>/swagger-docs/<filename|path_to_file>
    /// ```
    #[env("LARAVEL_SWAGGER_DOC_PATH", default = "swagger-docs")]
    pub doc_path: String,

    /// Laravel Swagger Index file
    ///
    /// This is the index OpenAPI file that Swagger read first.
    /// Accept both JSON and YAML.
    ///
    /// Default is `openapi.yaml`, so swagger will request:
    /// ```text
    /// <file_url>/<doc_path>/openapi.yaml
    /// ```
    /// at user visit Swagger UI/Editor.
    #[env("LARAVEL_SWAGGER_INDEX", default = "openapi.yaml")]
    pub index: String,

    /// Where OpenAPI files are stored, relative to the storage directory.
    #[env("LARAVEL_SWAGGER_FOLDER", default = "swagger")]
    pub folder: PathBuf,

    /// Laravel Swagger UI Switch
    ///
    /// This option may be used to disable Swagger UI.
    #[env("LARAVEL_SWAGGER_UI_ENABLED", default = true)]
    pub ui_enabled: bool,
    /// Route of Swagger UI
    #[env("LARAVEL_SWAGGER_UI_PATH", default = "swagger")]
    pub ui_path: String,
    /// HTML title of Swagger UI
    ///
    /// Default is `<APP_NAME> - SwaggerUI`.
    #[env("LARAVEL_SWAGGER_UI_TITLE")]
    pub ui_title: Option<String>,
    /// Specify which Swagger UI version should be used.
    #[env("LARAVEL_SWAGGER_UI_VERSION", default = semver::Version::new(5, 31, 0))]
    pub ui_version: semver::Version,

    /// Laravel Swagger Editor Switch
    ///
    /// This option may be used to disable Swagger editor.
    #[env("LARAVEL_SWAGGER_EDITOR_ENABLED", default = true)]
    pub editor_enabled: bool,
    /// Route of Swagger Editor
    #[env("LARAVEL_SWAGGER_EDITOR_PATH", default = "swagger-editor")]
    pub editor_path: String,
    /// HTML title of Swagger Editor
    ///
    /// Default is `<APP_NAME> - SwaggerEditor`.
    #[env("LARAVEL_SWAGGER_EDITOR_TITLE")]
    pub editor_title: Option<String>,
    /// Specify which Swagger Editor version should be used.
    ///
    /// Leave it empty if you want to use the default version of laravel-swagger.
    #[env("LARAVEL_SWAGGER_EDITOR_VERSION", default = semver::Version::new(5, 0, 3))]
    pub editor_version: semver::Version,
    /// Override getWorker().
    /// Used only when editor version is v5 or greater.
    ///
    /// See more: <https://github.com/hms5232/laravel-swagger/issues/1#issuecomment-3794011671>
    #[env("LARAVEL_SWAGGER_EDITOR_MONACO_OVERRIDE_GET_WORKER", default = true)]
    pub editor_monaco_override_get_worker: bool,

    /// Middleware to be applied to Swagger routes.
    ///
    /// Default is empty.
    ///
    /// ## Examples
    ///
    /// ```rust, no_run
    /// // src/app.rs
    ///
    /// use laravel::Application;
    /// use laravel::http::MiddlewareGroup;
    ///
    /// Application::configure()
    ///     .with_config(|config, _| {
    ///         config.section_mut::<laravel_swagger::SwaggerConfig>().middleware =
    ///             // for example, add authentication middleware if authentication is required
    ///             MiddlewareGroup::new().with(laravel::auth::Authenticate);
    ///     })
    /// #       .run();
    /// ```
    pub middleware: laravel::http::MiddlewareGroup,
}

/// Get URL of OpenAPI index
pub(crate) fn spec_index_url(config: &SwaggerConfig) -> String {
    let path = format!("{}/{}", config.doc_path, config.index);
    match &config.file_url {
        Some(base) => format!("{}/{}", base.trim_end_matches('/'), path),
        None => laravel::url::to(path.as_str()),
    }
}
