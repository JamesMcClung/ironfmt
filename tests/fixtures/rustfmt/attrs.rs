#[inline]
#[must_use]
pub fn f(x: u32) -> u32 {
    x
}

#[test]
fn t() {
    assert_eq!(f(1), 1);
}
