fn f<
    T,
    U,
>(x: T) {
    x.g::<A, B>();
    x.h::<
        Vec<A>,
        B,
    >();
}
