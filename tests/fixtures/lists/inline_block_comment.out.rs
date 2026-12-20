fn f() {
    foo(a /* a */, b);
    call(/* nothing */);
    let v = [/* first */ 1, 2 /* last */];
    let s = S { a: 1 /* a */, b };
    g(
        a,
        /* own line */ b
    );
    h(
        a /* ends line */
        ,
        b
    );
}
struct T {
    a: u8,
    /* b */ b: u8,
    c: u8, /* trails */
    d: u8,
}
fn h() {
    a;
    /* b */ b;
}
