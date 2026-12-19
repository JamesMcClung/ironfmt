#[rustfmt::skip]
fn table() -> [u8; 4] {
    [ 1,  2,
      3,  4 ]
}

#[rustfmt::skip]
const M: [[i32; 2]; 2] = [[1,  0],
                          [0,  1]];

mod inner {
    #![rustfmt::skip]
    fn a( x : u8 ) {}
}

#[cfg_attr(rustfmt, rustfmt::skip)]
fn legacy( ) {}

struct S {
    #[rustfmt::skip]
    a  : u8,
    b: u8,
}

fn f() {
    #[rustfmt::skip]
    let x = [ 1,0,
              0,1 ];
    let y = x;
}
