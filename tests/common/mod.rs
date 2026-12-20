#![allow(dead_code)]

use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use laravel_swagger::{LaravelSwaggerServiceProvider, SwaggerConfig};
use std::path::{Path, PathBuf};

/// Configure a test application with Laravel Swagger installed.
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(LaravelSwaggerServiceProvider);
        })
}

/// Test application builder
pub(crate) struct TestApp {
    builder: ApplicationBuilder,
}

impl TestApp {
    /// Create a test application with Laravel Swagger registered.
    pub fn new() -> Self {
        let new = Self {
            builder: configure(),
        };
        new.enable()
    }

    /// Enable Laravel Swagger.
    pub fn enable(self) -> Self {
        Self {
            builder: self
                .builder
                .with_envs([("LARAVEL_SWAGGER_ENABLED", "true")]),
        }
    }

    /// Disable Laravel Swagger.
    pub fn disable(self) -> Self {
        Self {
            builder: self
                .builder
                .with_envs([("LARAVEL_SWAGGER_ENABLED", "false")]),
        }
    }

    /// Create the application.
    pub fn create(self) -> Application {
        self.builder.create()
    }

    /// Set environment variables.
    pub fn envs(self, envs: Vec<(&str, &str)>) -> Self {
        Self {
            builder: self.builder.with_envs(envs),
        }
    }

    /// Set the fixture folder.
    pub fn fixture_folder(self) -> Self {
        Self {
            builder: self.builder.with_envs([(
                "LARAVEL_SWAGGER_FOLDER",
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("tests")
                    .join("fixtures")
                    .to_str()
                    .unwrap(),
            )]),
        }
    }

    /// Create a test application with Laravel Swagger enabled and test fixture folder.
    pub fn default() -> Self {
        Self::new().fixture_folder()
    }

    /// Add middleware to Laravel Swagger config
    pub fn middleware(self, middleware: impl laravel::http::IntoMiddleware + 'static) -> Self {
        Self {
            builder: self.builder.with_config(|config, _| {
                config.section_mut::<SwaggerConfig>().middleware =
                    laravel::http::MiddlewareGroup::new().with(middleware);
            }),
        }
    }
}

/// Copy fixtures to storage or given folder
pub(super) fn copy_fixtures(app: &Application, to: Option<PathBuf>) {
    let to = storage_path(app, to.unwrap_or("swagger".into()));
    let from = PathBuf::from("tests/fixtures/openapi.yaml");

    std::fs::create_dir_all(&to).expect("create test storage folder failed");
    std::fs::copy(from, to.join("openapi.yaml")).expect("copy fixtures failed");
}

/// Remove fixtures from storage or given folder
pub(super) fn clean_fixtures(app: &Application, path: Option<PathBuf>) {
    let path = storage_path(app, path.unwrap_or(PathBuf::from("swagger")));
    std::fs::remove_dir_all(&path).expect("remove test storage folder failed");
}

/// Get storage path
pub(crate) fn storage_path(app: &Application, path: PathBuf) -> PathBuf {
    app.config().app.storage_path(path)
}
