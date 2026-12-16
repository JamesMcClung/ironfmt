fn f() {
    match x {
        #[cfg(x)]
        A => 1,
        _ => 2,
    }
}
