use super::*;

#[test]
fn finds_free_ports_of_the_right_speed() {
    let status = "\
hub port sta spd dev      sockfd local_busid
hs  0000 006 003 00010001 000003 1-1
hs  0001 004 000 00000000 000000 0-0
hs  0002 005 000 00000000 000000 0-0
hs  0003 004 000 00000000 000000 0-0
ss  0008 004 000 00000000 000000 0-0
";
    assert_eq!(free_ports(status), [1, 3]);
    assert_eq!(free_ports(""), []);
}

#[test]
fn says_what_is_missing() {
    let denied = io::Error::from(io::ErrorKind::PermissionDenied);
    assert_eq!(reason(&denied), "padguin-usb lost its permission");
    let absent = io::Error::from(io::ErrorKind::NotFound);
    assert_eq!(reason(&absent), "the kernel module vhci-hcd is missing");
}
