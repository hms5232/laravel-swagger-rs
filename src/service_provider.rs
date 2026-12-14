use crate::SwaggerConfig;
use laravel::config::{Config, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;

/// Laravel Swagger Service Provider
///
/// # Examples
///
/// ```rust, no_run
/// use laravel::Application;
///
/// # fn main() {
/// Application::configure()
///     .with_providers(|providers| {
///         providers.add(laravel_swagger::LaravelSwaggerServiceProvider);
///     })
/// #       .run();
/// # }
// //! ```
pub struct LaravelSwaggerServiceProvider;

impl ServiceProvider for LaravelSwaggerServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        // auto discover config
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        let config = app.config().section::<SwaggerConfig>().clone();
        if !config.enabled {
            return;
        }

        // register routes
        app.routing().web(move |route| {
            route
                .middleware(config.middleware.clone())
                .group(|route| crate::route::register(route, &config));
        });

        // views namespace
        app.views()
            .namespace("swagger", laravel::embed!("resources/views"));
    }

    async fn boot(&self, _app: &Container) -> laravel::Result<()> {
        // Validate configuration or run startup checks...

        Ok(())
    }
}
