use super::*;

fn controller(model: Model, paired: bool, power: &str) -> Controller {
    Controller {
        model,
        paired,
        power: Power::decode(power),
        hz: None,
    }
}

fn sample() -> Status {
    Status {
        players: vec![
            Player {
                number: 1,
                mode: Mode::Ps5,
                joined: true,
                controllers: vec![
                    controller(Model::JoyConLeft, true, "9"),
                    controller(Model::JoyConRight, false, "4+"),
                ],
                input: Input {
                    buttons: Buttons::ZL | Buttons::GR,
                    left: Lean { x: -100, y: 7 },
                    right: Lean { x: 0, y: 100 },
                },
                output: Input {
                    buttons: Buttons::ZL,
                    left: Lean { x: 7, y: -100 },
                    right: Lean::default(),
                },
            },
            Player {
                number: 3,
                mode: Mode::Xbox360,
                joined: false,
                controllers: vec![Controller {
                    hz: Some(133),
                    ..controller(Model::ProController, true, "unknown")
                }],
                input: Input::default(),
                output: Input::default(),
            },
        ],
        problems: vec![
            "no powered Bluetooth adapter found".into(),
            "config.toml, line 3: oops".into(),
        ],
        game: Some(Game {
            label: "Fall Guys".into(),
            key: Some("fall guys".into()),
        }),
        mode: Mode::Switch,
        grip: Grip::Separate,
        vibration: Percent::new(80).unwrap(),
        emulators: Emulators::Blocked(26760),
    }
}

#[test]
fn survives_the_trip() {
    let ready = Status {
        emulators: Emulators::Ready(1024),
        ..Status::default()
    };
    for status in [sample(), ready, Status::default()] {
        assert_eq!(Status::parse(&status.encode()), Some(status));
    }
    // A problem must not be able to add lines of its own.
    let tricky = Status {
        problems: vec!["bad\nplayer 1 ps5 single".into()],
        game: Some(Game {
            label: "worse\nplayer 1 ps5 single".into(),
            key: None,
        }),
        ..Status::default()
    };
    assert_eq!(Status::parse(&tricky.encode()).unwrap().players, []);
}

#[test]
fn rejects_nonsense() {
    for bad in [
        "hello",
        "mode wii",
        "grip loose",
        "pace 133",
        "player 1 ps5 single\npace 133",
        "player 1 ps5",
        "player x ps5 single",
        "controller pro paired 9",
        "rules x",
        "vibration 101",
        "emulators maybe",
        "emulators ready",
        "emulators ready 65536",
        "input 0 0 0 0 0",
        "player 1 ps5 single\ninput 0 0 0 0",
        "player 1 ps5 single\ninput 0 0 0 0 200",
        "output 0 0 0 0 0",
        "player 1 ps5 single\noutput 0",
    ] {
        assert_eq!(Status::parse(bad), None);
    }
}

#[test]
fn reads_well() {
    assert_eq!(
        sample().to_string(),
        "  Problem: no powered Bluetooth adapter found\n\
         \x20 Problem: config.toml, line 3: oops\n\
         \x20 Playing Fall Guys with its own settings\n\
         \x20 Vibration at 80%\n\
         \x20 Joy-Con stay separate\n\
         \x20 Emulators cannot read motion: something else is using port 26760\n\
         \x20 Player 1 (PS5): Joy-Con 2 (L) 100% + Joy-Con 2 (R) 44%, charging\n\
         \x20 Player 3 (Xbox 360): Pro Controller 2, 133 Hz"
    );
    let nobody = Status {
        emulators: Emulators::Ready(26760),
        ..Status::default()
    };
    assert_eq!(nobody.to_string(), "  No controllers connected");
}

#[test]
fn other_versions_understand_each_other() {
    // An older one tells less, and a later one more.
    let text = "vibration 80\nweather sunny\nplayer 1 ps5 single\ncontroller pro paired 9";
    let status = Status::parse(text).unwrap();
    assert_eq!(status.grip, Grip::Joined);
    assert_eq!(status.players[0].controllers[0].hz, None);
}
