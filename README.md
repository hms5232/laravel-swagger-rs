# laravel-swagger-rs
Rust version of laravel-swagger for Laravel Rust.

## Installation

```bash
cargo add laravel-swagger-rs --git https://github.com/hms5232/laravel-swagger-rs.git
```

or edit `Cargo.toml`:

```toml
[dependencies]
laravel-swagger-rs = { version = "0.1.0", git = "https://github.com/hms5232/laravel-swagger-rs.git" }
```

then register provider in `src/app.rs`:

```rust
use laravel_swagger_rs::LaravelSwaggerServiceProvider;

use laravel::Application;

Application::configure()
    .with_providers(|providers| {
        providers.add(laravel_swagger_rs::LaravelSwaggerServiceProvider);
    })
```
