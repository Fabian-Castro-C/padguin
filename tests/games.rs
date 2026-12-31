use super::*;

const PROTON: [&str; 12] = [
    "/home/me/.local/share/Steam/steamrt64/reaper",
    "SteamLaunch",
    "AppId=1097150",
    "--",
    "/home/me/.local/share/Steam/steamapps/common/SteamLinuxRuntime_4/_v2-entry-point",
    "--verb=waitforexitandrun",
    "--",
    "/home/me/.local/share/Steam/steamapps/common/Proton - Experimental/proton",
    "waitforexitandrun",
    "/mnt/games/SteamLibrary/steamapps/common/Fall Guys/FallGuys_client.exe",
    "-fullscreen",
    "",
];

#[test]
fn recognizes_steam_games() {
    let game = Program::from_command(&PROTON).unwrap();
    assert!(game.is_game);
    assert_eq!(game.label, "Fall Guys");
    for name in ["Fall Guys", "fallguys", "FALL-GUYS", "1097150"] {
        assert!(game.is_called(name), "{name}");
    }
    for name in ["Fall", "Proton - Experimental", "reaper", ""] {
        assert!(!game.is_called(name), "{name}");
    }
}

#[test]
fn a_steam_game_without_a_folder_has_a_number() {
    let game = Program::from_command(&["reaper", "SteamLaunch", "AppId=42", "--", "/opt/game"]);
    let game = game.unwrap();
    assert_eq!(game.label, "Steam game 42");
    assert!(game.is_called("42"));
}

#[test]
fn recognizes_other_programs_by_their_file() {
    for (path, name) in [
        ("/usr/bin/dolphin-emu", "Dolphin Emu"),
        (r"Z:\mnt\games\Celeste.exe", "celeste"),
        (r"C:\Games\DOOM.EXE", "doom"),
        ("./ñandú", "ÑANDÚ"),
    ] {
        let program = Program::from_command(&[path]).unwrap();
        assert!(!program.is_game);
        assert!(program.is_called(name), "{name}");
    }
    // Kernel threads have no command.
    assert_eq!(Program::from_command(&[""]), None);
    assert_eq!(Program::from_command(&[]), None);
}

#[test]
fn sees_itself_running() {
    let me = std::env::args().next().unwrap();
    let me = file_name(&me);
    assert!(running().unwrap().iter().any(|p| p.is_called(me)));
}
