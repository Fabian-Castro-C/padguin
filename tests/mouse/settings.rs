use super::*;

fn changes(text: &str) -> Result<Changes, String> {
    toml_edit::de::from_str(text).map_err(|e| e.message().to_string())
}

#[test]
fn changes_only_what_the_user_wrote() {
    let general = changes("gyro = 'zl'\ntable_speed = 2\nbuttons.R = 'RightClick'").unwrap();
    let game = changes("table = false").unwrap();
    let settings = Settings::default().with(&general).with(&game);
    assert_eq!(settings.gyro, Gyro::While(Buttons::ZL));
    assert_eq!(settings.table_speed.get(), 2.0);
    assert_eq!(settings.gyro_speed.get(), 1.0);
    assert!(!settings.table);
    assert_eq!(settings.buttons.clicks(Buttons::R), Clicks::RIGHT);
    assert_eq!(settings.buttons.clicks(Buttons::L), Clicks::LEFT);
}

#[test]
fn explains_mistakes() {
    for (text, expected) in [
        ("gyro = 'sometimes'", "no button called `sometimes`"),
        ("gyro_speed = 0", "from 0.1 to 10"),
        ("fast = true", "unknown field"),
    ] {
        let error = changes(text).unwrap_err();
        assert!(error.contains(expected), "{error}");
    }
}
