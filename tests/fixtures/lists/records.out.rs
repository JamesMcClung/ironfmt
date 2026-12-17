fn f() {
    let s = S { a: 1, b };
    let s = S {
        a: 1,
        b,
    };
    let s = S { a, ..base };
    let s = S {
        a,
        ..base
    };
    let s = S {};
}
