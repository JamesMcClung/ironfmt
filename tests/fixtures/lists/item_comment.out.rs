fn f() {
    let s = S {
        #[cfg(x)] // c
        a: 1
    };
    g(
        #[cfg(x)] // c
        a
    );
    let t = S { a: 1, /* inline */ b: 2 };
}
struct T {
    a: u8, // c
    b: u8
}
enum E {
    A, // c
    B
}
