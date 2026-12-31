use super::*;
use crate::config::Config;

const HALF: i64 = 50;

fn edited(text: &str, game: Option<&str>) -> String {
    edit(text, game, Percent::try_from(HALF).unwrap()).unwrap()
}

fn folder(name: &str) -> PathBuf {
    let folder = env::temp_dir().join(format!("sw2pad-{name}-{}", std::process::id()));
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
fn edits_only_the_number() {
    let text = "# Mine\nvibration = 80  # not too strong\n\n[buttons]\nGL = 'A' # jump\n";
    assert_eq!(edited(text, None), text.replace("80", "50"));
    assert_eq!(edited("", None), "vibration = 50\n");
    // It must not end up inside of the table.
    let config = Config::parse(&edited("[buttons]\nGL = 'A'\n", None)).unwrap();
    assert_eq!(i64::from(config.vibration.get()), HALF);
}

#[test]
fn edits_the_game_that_has_its_own() {
    let text = "vibration = 80\n[games.a]\nvibration = 70\n[games.b]\nmode = 'ps5'\n";
    assert_eq!(edited(text, Some("a")), text.replace("70", "50"));
    assert_eq!(edited(text, Some("b")), text.replace("80", "50"));
    assert_eq!(edited(text, Some("c")), text.replace("80", "50"));
}

#[test]
fn does_not_touch_a_broken_file() {
    assert!(edit("vibration = ", None, Percent::FULL).is_err());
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
