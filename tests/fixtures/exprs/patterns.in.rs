fn f() {
    match x {
        ref  mut a @ Some( _ ) => 1,
        & mut b => 2,
        S { a : c, .. } => 3,
        - 1 ..= 5 => 4,
        ( d ) => 5,
        box e => 6,
    }
}
