# laravel-swagger-rs

Serve your OpenAPI JSON or YAML files with Swagger UI and Swagger Editor in Laravel Rust.

Rust version of [laravel-swagger](https://github.com/hms5232/laravel-swagger) for [Laravel Rust](https://laravel.com/rust/docs/installation).

## Installation

```bash
cargo add laravel-swagger --git https://github.com/hms5232/laravel-swagger-rs.git
```

or edit `Cargo.toml`:

```toml
[dependencies]
laravel-swagger = { version = "0.1.0", git = "https://github.com/hms5232/laravel-swagger-rs.git" }
```

then register provider in `src/app.rs`:

```rust
use laravel::Application;

Application::configure()
    .with_providers(|providers| {
        providers.add(laravel_swagger::LaravelSwaggerServiceProvider);
    })
```

## Usage

1. Enable Laravel Swagger in your `.env`:

   ```dotenv
   LARAVEL_SWAGGER_ENABLED=true
   ```

2. Put your OpenAPI files under `storage/swagger`. The entry file is `openapi.yaml` by default, and it may `$ref` other files in the same folder or its subfolders:

   ```text
   storage/swagger/
   ├── openapi.yaml
   └── schemas/
       └── user.yaml
   ```

3. Visit the pages:

   - Swagger UI: `<APP_URL>/swagger`
   - Swagger Editor: `<APP_URL>/swagger-editor`

   Your files are served from `<APP_URL>/swagger-docs/<path>`.

### Configuration

Every option is read from an environment variable, such as `LARAVEL_SWAGGER_UI_PATH` or `LARAVEL_SWAGGER_EDITOR_VERSION`.
See [`SwaggerConfig`](src/config.rs) for the full list, defaults, and descriptions.

You may also override options in `src/app.rs` with `with_config`:

```rust
Application::configure()
    .with_config(|config, _| {
        config.section_mut::<laravel_swagger::SwaggerConfig>().ui_path = "docs".into();
    })
```

### Middleware

The routes are open to anyone by default. Middleware can't be set from the environment, so add it in `with_config`:

```rust
use laravel::auth::Authenticate;
use laravel::http::MiddlewareGroup;
use laravel_swagger::SwaggerConfig;

Application::configure()
    .with_config(|config, _| {
        config.section_mut::<SwaggerConfig>().middleware = MiddlewareGroup::new()
            .with(Authenticate);
    })
```

The middleware applies to Swagger UI, Swagger Editor, and your OpenAPI files.

### Differences from the PHP version

This package follows [hms5232/laravel-swagger](https://github.com/hms5232/laravel-swagger), but it isn't a drop-in replacement. Notably:

- Switches end with `_ENABLED`, for example `LARAVEL_SWAGGER_ENABLED` instead of `LARAVEL_SWAGGER_ENABLE`.
- To turn off Swagger UI or Swagger Editor, set `LARAVEL_SWAGGER_UI_ENABLED=false` or `LARAVEL_SWAGGER_EDITOR_ENABLED=false`. Setting the path to `null` doesn't work.
- Versions must be full semver, such as `5.31.0`.
- `LARAVEL_SWAGGER_FOLDER` is relative to the storage directory. Absolute paths still work.
- There's no config file to publish. Use environment variables or `with_config`.

See [`SwaggerConfig`](src/config.rs) for details of each option.

## LICENSE

[MIT](LICENSE)
