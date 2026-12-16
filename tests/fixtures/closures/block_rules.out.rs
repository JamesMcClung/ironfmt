fn f() {
    a.map(|x| {
        let y = x;
        y
    });
    a.map(|x| { /* c */
        x
    });
    a.map(|x| {
        x
    });
    a.map(|x| {
        foo(
            x,
        )
    });
}
