use super::*;

#[test]
fn accepts_whoever_can_write_to_the_device() {
    assert!(check_with(Path::new("/dev/null")).is_ok());
}

#[test]
fn refuses_and_says_why() {
    let error = check_with(Path::new("/dev/there-is-no-such-device")).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::NotFound);
    assert!(
        error
            .to_string()
            .starts_with("only whoever is using this computer")
    );
}
