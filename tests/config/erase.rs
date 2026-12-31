use super::*;

const FILE: &str = "\
# About the whole file.

# Not too strong.
vibration = 80 # percent
[buttons]
# For jumping.
GL = 'A'
\"L+ZL\" = '''
none'''
GR = 'B'";

#[test]
fn takes_the_line_and_leaves_the_comments_above() {
    let without = |line: &str| Some(FILE.replace(line, ""));
    let vibration = erase(FILE, &[], |name| name == "vibration");
    assert_eq!(vibration, without("vibration = 80 # percent\n"));
    let long = erase(FILE, &["buttons"], |name| name == "L+ZL");
    assert_eq!(long, without("\"L+ZL\" = '''\nnone'''\n"));
    // The last line may have no end.
    let last = erase(FILE, &["buttons"], |name| name == "GR");
    assert_eq!(last, without("GR = 'B'"));
}

#[test]
fn takes_several_at_once() {
    let rest = erase(FILE, &["buttons"], |_| true).unwrap();
    assert!(rest.ends_with("[buttons]\n# For jumping.\n"), "{rest}");
    assert_eq!(erase(FILE, &["buttons"], |_| false).as_deref(), Some(FILE));
}

#[test]
fn leaves_lines_with_more_than_one() {
    let shared = "buttons = { GL = 'A', GR = 'B' }\n";
    assert_eq!(erase(shared, &["buttons"], |name| name == "GL"), None);
    assert_eq!(erase(FILE, &["games", "Hades"], |_| true), None);
}

#[test]
fn finds_names_with_dots() {
    let file = "mouse.gyro = 'ZL'\nmouse.table = false\n";
    let rest = erase(file, &["mouse"], |name| name == "gyro");
    assert_eq!(rest.as_deref(), Some("mouse.table = false\n"));
}
