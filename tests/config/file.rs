use super::*;
use crate::config::Config;

fn folder(name: &str) -> PathBuf {
    let folder = env::temp_dir().join(format!("padguin-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    folder
}

#[test]
fn the_template_works() {
    let config = Config::parse(TEMPLATE).unwrap();
    let usual = Config::default();
    assert_eq!(config.profile(&[]), usual.profile(&[]));
    // So do its examples.
    let is_example = |l: &&str| l.contains(" = ") || l.trim_start_matches("# ").starts_with('[');
    let lines = TEMPLATE.lines().filter(is_example);
    let examples: Vec<_> = lines.map(|l| l.trim_start_matches("# ")).collect();
    let config = Config::parse(&examples.join("\n")).unwrap();
    assert_ne!(config.buttons, Config::default().buttons);
    assert_ne!(config.mouse, usual.mouse);
    assert_eq!(config.games.len(), 1);
}

#[test]
fn vibration_goes_to_the_game_that_has_its_own() {
    let folder = folder("vibration");
    let path = folder.join("config.toml");
    let text = "vibration = 80\n[games.a]\nvibration = 70\n[games.b]\nmode = 'ps5'\n";
    let half = Percent::new(50).unwrap();
    for (game, old) in [
        (Some("a"), "70"),
        (Some("b"), "80"),
        (Some("c"), "80"),
        (None, "80"),
    ] {
        fs::write(&path, text).unwrap();
        set_vibration(&path, game, half).unwrap();
        assert_eq!(read(&path).unwrap(), text.replace(old, "50"), "{game:?}");
    }
    fs::write(&path, "vibration = ").unwrap();
    assert!(set_vibration(&path, None, half).is_err());
    assert_eq!(read(&path).unwrap(), "vibration = ");
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn creates_the_file_once() {
    let folder = folder("create");
    let path = folder.join("deeper/config.toml");
    assert_eq!(read(&path).unwrap(), "");
    create(&path).unwrap();
    assert_eq!(read(&path).unwrap(), TEMPLATE);
    fs::write(&path, "vibration = 1").unwrap();
    create(&path).unwrap();
    assert_eq!(read(&path).unwrap(), "vibration = 1");
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn keeps_links() {
    let folder = folder("links");
    let (real, link) = (folder.join("dotfile"), folder.join("config.toml"));
    fs::write(&real, "vibration = 1\n").unwrap();
    std::os::unix::fs::symlink(&real, &link).unwrap();
    set_vibration(&link, None, Percent::FULL).unwrap();
    assert!(link.is_symlink());
    assert_eq!(read(&real).unwrap(), "vibration = 100\n");
    fs::remove_dir_all(folder).unwrap();
}
