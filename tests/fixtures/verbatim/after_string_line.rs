fn f() {
    foo(r"
 a", |x| match x {
        1 => 2,
    });
}
