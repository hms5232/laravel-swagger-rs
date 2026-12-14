//! Serve your OpenAPI JSON or YAML files with Swagger UI and Swagger Editor in
//! [Laravel Rust](https://laravel.com/rust/docs/installation).
//!
//! This crate is for spec-first workflows: you write the OpenAPI files, and it serves them. It
//! doesn't generate documentation from your code.
//!
//! # Quick Start
//!
//! Register [`LaravelSwaggerServiceProvider`] in `src/app.rs`:
//!
//! ```rust, no_run
//! use laravel::Application;
//!
//! # fn main() {
//! Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(laravel_swagger::LaravelSwaggerServiceProvider);
//!     })
//! #       .run();
//! # }
//! ```
//!
//! Then turn it on in `.env`, since it registers no routes by default:
//!
//! ```dotenv
//! LARAVEL_SWAGGER_ENABLED=true
//! ```
//!
//! Put your files under `storage/swagger`, with `openapi.yaml` as the entry file. They may
//! `$ref` other files in the same folder or its subfolders.
//!
//! # Routes
//!
//! | Route | Serves |
//! | --- | --- |
//! | `/swagger` | Swagger UI |
//! | `/swagger-editor` | Swagger Editor |
//! | `/swagger-docs/{path}` | Your OpenAPI files |
//!
//! Every path, title, and version can be changed. See [`SwaggerConfig`] for each option, and
//! [`SwaggerConfig::from_env`] for the environment variables and their defaults.
//!
//! The routes are open to anyone. To protect them, set
//! [`SwaggerConfig::middleware`] in `with_config`.

mod config;
mod handler;
mod route;
mod service_provider;

pub use config::SwaggerConfig;
pub use service_provider::LaravelSwaggerServiceProvider;
