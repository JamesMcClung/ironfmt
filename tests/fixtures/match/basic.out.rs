fn f() {
    match x {
        A | B if g => 1,
        C =>
            { 2 }
        D => {
            foo();
            3
        },

        _ => 4
    }
    match y {}
}
