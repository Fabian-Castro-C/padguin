use super::*;

#[test]
fn runs_this_very_program() {
    let unit = unit(Path::new("/opt/my games/padguin")).unwrap();
    assert!(unit.contains("\nExecStart=\"/opt/my games/padguin\" run\n"));
}

#[test]
fn systemd_takes_the_path_literally() {
    let unit = unit(Path::new(r#"/a%h/$HOME/"b"\c"#)).unwrap();
    assert!(unit.contains(r#"ExecStart="/a%%h/$$HOME/\"b\"\\c" run"#));
}
