fn f() {
    a.map(move |x| x);
    a.map(|
        x,
        y,
    | x);
    a.map(|| 1);
    a.map(async move |x: u8| x);
}
