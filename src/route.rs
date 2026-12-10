use crate::{SwaggerConfig, handler};
use laravel::routing::Router;

/// Register routes
pub(crate) fn register(route: &mut Router, config: &SwaggerConfig) {
    if config.ui_enabled {
        route.get(
            &format!("/{}", config.ui_path.trim_matches('/')),
            handler::ui,
        );
    }
}
