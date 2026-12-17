fn f() {
    foo(r"
 a", |x| m! {
        f();
    });
}
