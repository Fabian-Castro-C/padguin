use std::fs;

use super::*;

#[test]
fn a_mistake_keeps_the_last_good_settings() {
    let path = std::env::temp_dir().join(format!("padguin-watch-{}.toml", std::process::id()));
    let _ = fs::remove_file(&path);
    let there = Ok(path.clone());
    let mut watcher = Watcher::default();
    let mut look = |text: Option<&str>| {
        if let Some(text) = text {
            fs::write(&path, text).unwrap();
        }
        let (profile, problem) = watcher.look(&there);
        (profile.vibration.get(), problem.is_some())
    };
    assert_eq!(look(None), (100, false));
    assert_eq!(look(Some("vibration = 40")), (40, false));
    assert_eq!(look(Some("vibration = ")), (40, true));
    assert_eq!(look(None), (40, true));
    assert_eq!(look(Some("vibration = 60")), (60, false));
    fs::remove_file(&path).unwrap();
    // Without the file, everything goes back to normal.
    assert_eq!(watcher.look(&Ok(path)).0, Profile::default());
}
