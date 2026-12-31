use super::*;
use crate::gamepad::Mode;
use crate::players::Grip;

fn survives_the_trip<S: Setting + std::fmt::Debug>() {
    for &(value, name) in S::VALUES {
        assert_eq!(value.name(), name);
        assert_eq!(S::parse(&format!("{name}\n")), Some(value));
    }
    assert_eq!(S::parse("something else"), None);
}

#[test]
fn reads_back_what_it_writes() {
    survives_the_trip::<Grip>();
    survives_the_trip::<Mode>();
}
