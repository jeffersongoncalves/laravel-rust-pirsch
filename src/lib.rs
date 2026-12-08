//! Pirsch Analytics script for Laravel for Rust, configured from the database.
//!
//! [`PirschSettings`] is stored with
//! [laravel-rust-settings](https://github.com/jeffersongoncalves/laravel-rust-settings) in the
//! same `pirsch` group as the PHP package. [`render`] returns the HTML for your layout.

#[allow(unused_imports)]
use laravel_rust_settings::Settings;
use serde::{Deserialize, Serialize};

/// HTML-escape text for content and quoted attributes.
#[allow(dead_code)]
fn e(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#039;")
}

/// A JSON value safe inside a `<script>` (Laravel's `Js::from` / `@json` with the HEX flags).
#[allow(dead_code)]
fn js(value: impl Serialize) -> String {
    serde_json::to_string(&value)
        .unwrap_or_default()
        .replace('<', "\\u003C")
        .replace('>', "\\u003E")
        .replace('&', "\\u0026")
        .replace('\'', "\\u0027")
}

#[allow(dead_code)]
fn nonce_attribute(nonce: Option<&str>) -> String {
    nonce.map_or_else(String::new, |nonce| format!(" nonce=\"{}\"", e(nonce)))
}

/// The `pirsch` settings group.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PirschSettings {
    /// Pirsch identification code (letters and digits). Anything else = no script.
    pub identification_code: Option<String>,
}

impl Settings for PirschSettings {
    const GROUP: &'static str = "pirsch";
}

impl PirschSettings {
    /// Whether the identification code is letters and digits only.
    #[must_use]
    pub fn is_configured(&self) -> bool {
        self.identification_code
            .as_deref()
            .is_some_and(|code| !code.is_empty() && code.chars().all(|c| c.is_ascii_alphanumeric()))
    }
}

/// The Pirsch `<script>`, or `""` without a valid identification code.
#[must_use]
pub fn script(settings: &PirschSettings, nonce: Option<&str>) -> String {
    match settings
        .identification_code
        .as_deref()
        .filter(|_| settings.is_configured())
    {
        Some(code) => format!(
            r#"<script{} defer src="https://api.pirsch.io/pa.js" id="pianjs" data-code="{code}"></script>"#,
            nonce_attribute(nonce)
        ),
        None => String::new(),
    }
}

/// [`script`] with the stored settings and the request's CSP nonce
/// (`laravel::view::csp_nonce`, set by e.g. laravel-rust-security-headers).
///
/// # Errors
///
/// When the settings can't be read.
pub async fn render() -> laravel::Result<String> {
    let settings = laravel_rust_settings::get::<PirschSettings>().await?;
    Ok(script(&settings, laravel::view::csp_nonce().as_deref()))
}
