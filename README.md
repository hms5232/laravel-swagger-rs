# laravel-swagger-rs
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

## LICENSE

[MIT](LICENSE)
