![Laravel Rust Pirsch](banners/laravel-rust-pirsch.png)

# Laravel Rust Pirsch

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-pirsch?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-pirsch/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-pirsch/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-pirsch/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-pirsch?style=flat-square)](LICENSE.md)

[Pirsch Analytics script](https://pirsch.io) for [Laravel for Rust](https://laravel.com/rust), with its settings stored in the database: change them without a deploy.

Rust port of [jeffersongoncalves/laravel-pirsch](https://github.com/jeffersongoncalves/laravel-pirsch). The settings live in the same `settings` rows (group `pirsch`), through [laravel-rust-settings](https://github.com/jeffersongoncalves/laravel-rust-settings), so a PHP app and a Rust app can share them.

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
jeffersongoncalves-laravel-rust-pirsch = "0.1"
jeffersongoncalves-laravel-rust-settings = "0.1"
```

Register the settings provider (it creates the `settings` table):

```rust
providers.add(laravel_rust_settings::SettingsServiceProvider);
```

## Usage

```rust
use laravel_rust_pirsch::PirschSettings;

laravel_rust_settings::save(&PirschSettings {
    identification_code: Some("AbC123".into()),
})
.await?;

// in your layout's <head>; "" without a valid code
let pirsch = laravel_rust_pirsch::render().await?;
```

`render` adds the request's CSP nonce (`laravel::view::csp_nonce()`, set by [laravel-rust-security-headers](https://github.com/jeffersongoncalves/laravel-rust-security-headers)). `script(&settings, nonce)` renders from given settings.

## Settings

| Setting | Default | Meaning |
|---|---|---|
| `identification_code` | `None` | Pirsch identification code (letters and digits). Anything else renders nothing. |

Missing rows read as the defaults above (the PHP settings migration's values).

## Errors

`render` fails when the settings can't be read.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
