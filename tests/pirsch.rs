use laravel_rust_pirsch::{PirschSettings, script};

fn settings(code: &str) -> PirschSettings {
    PirschSettings {
        identification_code: Some(code.into()),
    }
}

#[test]
fn renders_the_script_for_a_valid_code() {
    assert_eq!(
        script(&settings("AbC123"), Some("n")),
        r#"<script nonce="n" defer src="https://api.pirsch.io/pa.js" id="pianjs" data-code="AbC123"></script>"#
    );
}

#[test]
fn renders_nothing_without_a_valid_code() {
    assert_eq!(script(&PirschSettings::default(), None), "");
    assert_eq!(script(&settings("abc\"x"), None), "");
}
