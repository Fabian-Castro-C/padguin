use super::*;

fn parse<'a>(args: &[&'a str]) -> Option<Set<'a>> {
    Set::parse(args)
}

#[test]
fn understands_names_values_and_games() {
    let set = |game, wish| Some(Set { game, wish });
    assert_eq!(parse(&[]), set(None, Wish::List));
    let show = Wish::Show("mouse.gyro");
    assert_eq!(parse(&["mouse.gyro"]), set(None, show));
    let change = Wish::Change("buttons.GL", "A");
    let args = ["--game", "Fall Guys", "buttons.GL", "A"];
    assert_eq!(parse(&args), set(Some("Fall Guys"), change));
    assert_eq!(parse(&args[2..]), set(None, change));
    assert_eq!(parse(&args[..2]), set(Some("Fall Guys"), Wish::List));
    let forget = parse(&["--game", "Hades", "default"]);
    assert_eq!(forget, set(Some("Hades"), Wish::ForgetGame));
    for bad in [&["--game"][..], &["--all"], &["a", "b", "c"]] {
        assert_eq!(parse(bad), None);
    }
}

#[test]
fn refuses_what_cannot_be_for_that_game() {
    let key = |args: &[&'static str], name| parse(args).unwrap().key(name);
    assert_eq!(key(&[], "vibration"), Ok(Key::Vibration));
    assert_eq!(key(&["--game", "Hades"], "mode"), Ok(Key::Mode));
    assert!(key(&[], "mode").unwrap_err().contains("sw2pad mode"));
    let port = key(&["--game", "Hades"], "cemuhook.port");
    assert!(port.unwrap_err().contains("every game"));
    assert!(key(&[], "turbo").unwrap_err().contains("`turbo`"));
}

#[test]
fn lists_what_can_be_typed_again() {
    let choices = Choices {
        games: vec!["Fall Guys".into(), "Hades".into()],
        buttons: vec![(crate::protocol::buttons::Buttons::GL, "LStick".into())],
        ..Choices::default()
    };
    let text = list(&choices, false);
    let start =
        "vibration             100\nbuttons.GL            LStick\nmouse.table           on\n";
    assert!(text.starts_with(start), "{text}");
    assert!(text.contains("\nmouse.buttons.L       LeftClick\n"));
    let end = "\ncemuhook.port         26760\n\nGames with their own settings: Fall Guys, Hades";
    assert!(text.ends_with(end), "{text}");

    let mut hades = choices;
    hades.own = vec![Key::Vibration];
    let text = list(&hades, true);
    let start = "mode                  default       as always\nvibration             100\n";
    assert!(text.starts_with(start), "{text}");
    assert!(!text.contains("cemuhook"));
}
