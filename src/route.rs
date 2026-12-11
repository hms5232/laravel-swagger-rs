use crate::{SwaggerConfig, handler};
use laravel::routing::Router;

/// Register routes
pub(crate) fn register(route: &mut Router, config: &SwaggerConfig) {
    let doc = config.doc_path.trim_matches('/');
    route.get(&format!("/{doc}/{{*path}}"), handler::file);

    if config.ui_enabled {
        route.get(
            &format!("/{}", config.ui_path.trim_matches('/')),
            handler::ui,
        );
    }

    if config.editor_enabled {
        route.get(
            &format!("/{}", config.editor_path.trim_matches('/')),
            handler::editor,
        );
    }
}
