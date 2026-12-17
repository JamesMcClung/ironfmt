fn f<T>() where
    T: X,
{}
fn g<T>()
where
    T: X + Y,
    U: Z,
{}
fn h<T>() where T: X {}
impl<T> A for B<T>
where T: C
{}
fn i<T>() where
    T: X
        + Y,
{}
struct P<T>(T)
where
    T: X;
