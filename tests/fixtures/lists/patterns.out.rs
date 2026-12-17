fn f() {
    match x {
        Some((a, b)) => 1,
        S { a, .. } => 2,
        [a, b, ..] => 3,
        T {
            a,
            b,
        } => 4,
    }
}
