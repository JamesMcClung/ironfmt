fn f() {
    foo(r"
 a", |x| loop {
        f();
    });
}
