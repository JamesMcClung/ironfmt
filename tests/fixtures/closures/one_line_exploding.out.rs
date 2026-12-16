fn f() {
    let g = |x| {
        f(
            a,
        )
    };
    let g = |x| {
        a.b(|y| {
            let z = y;
            z
        })
    };
    let g = |x| {
        {
            x
        }
    };
    let g = |x| {
        #[allow(x)]
        x.y()
    };
}
