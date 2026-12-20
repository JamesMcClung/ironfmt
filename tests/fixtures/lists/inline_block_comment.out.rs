fn f() {
    foo(a /* a */, b);
    call(/* nothing */);
    let v = [/* first */ 1, 2 /* last */];
    let s = S { a: 1 /* a */, b };
    h(
        a /* ends line */
        ,
        b
    );
}
