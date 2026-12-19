fn f() {
    let Some(a) = b else { return };
    let Some(c) = d else {
        return;
    };
    let Some(e) = f else {
        g();
        return
    };
}
