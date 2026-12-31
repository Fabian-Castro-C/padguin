use super::*;

fn parse(text: &str) -> Result<Settings, String> {
    toml_edit::de::from_str(text).map_err(|e| e.message().to_string())
}

#[test]
fn works_unless_told_otherwise() {
    let usual = parse("").unwrap();
    assert_eq!((usual.enabled, usual.port.get()), (true, 26760));
    let off = parse("enabled = false").unwrap();
    assert_eq!((off.enabled, off.port.get()), (false, 26760));
    assert_eq!(parse("port = 26761").unwrap().port.get(), 26761);
}

#[test]
fn explains_mistakes() {
    for (text, expected) in [
        ("port = 80", "from 1024 to 65535"),
        ("port = 65536", "from 1024 to 65535"),
        ("port = -1", "from 1024 to 65535"),
        ("on = true", "unknown field"),
    ] {
        let error = parse(text).unwrap_err();
        assert!(error.contains(expected), "{error}");
    }
}
