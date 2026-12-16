fn f() {
    #[cfg(x)]
    foo();
    #[cfg(x)]
    a.b();
}
