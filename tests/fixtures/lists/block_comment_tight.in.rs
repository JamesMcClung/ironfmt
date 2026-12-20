struct S {
    a: u8 /* a */,
    b: [u8; 2 /* two */],
}
fn f() {
    x /* c */;
    g(
        ( /* inner */ a),
    );
}
fn g<T /* t */, U>(x: Vec<T /* t */ >) -> Option< /* o */ u8> {
    let w = ! /* not */ x;
    let r = & /* ref */ x;
    let n = - /* neg */ 1;
    let q = x /* q */ ?;
    let lt = a < /* c */ b;
    let gt = a /* c */ > b;
    foo::< /* t */ u8>();
}
fn h() {
    let p = a:: /* seg */ b;
    let f = x. /* field */ y;
}
