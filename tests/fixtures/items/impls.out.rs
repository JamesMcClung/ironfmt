impl<T> Tr for P<T> {
    const N: u8 = 1;

    fn f() {}
    fn g() {}
}
trait Tr {
    type A;
    fn g();
}
impl X {}
mod m {
    use a::{b, c::{
        d,
        e,
    }};
}
extern "C" {
    fn h();
}
