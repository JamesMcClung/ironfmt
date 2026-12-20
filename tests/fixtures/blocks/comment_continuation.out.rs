fn f() {
    return // c
        x;
    let y = // c
        5;
    let z =
        // own line
        5;
    let w = /* ends line */
        6;
    if // c
        x
    {}
    if a {} // c
    else {}
    break 'a // c
    ;
    return x // trailing
}
struct S // c
{
    a: u8,
}
