use super::*;

#[test]
fn matches_the_kernel_struct_sizes() {
    assert_eq!(size_of::<SockaddrHci>(), 6);
    assert_eq!(size_of::<Filter>(), 16);
}
