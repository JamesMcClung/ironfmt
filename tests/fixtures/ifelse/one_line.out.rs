fn f() {
    let x = if a { 1 } else { 2 };
    let y = if a {
        1
    } else {
        2
    };
    let z = if a {
        1
    } else {
        f();
        2
    };
    if done { return }
}
