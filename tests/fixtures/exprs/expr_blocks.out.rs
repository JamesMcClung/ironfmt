struct A<const N: usize>([u8; { N }], Foo<{ N + 1 }>);
fn f() {
    let b = foo::<{ N + 1 }, T>();
    let a = unsafe { *p };
    let c = &unsafe { *p };
    let d = S { a: unsafe { x } };
    let e = unsafe {
        g();
        *p
    };
    unsafe {
        h()
    }
}
