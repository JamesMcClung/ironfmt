fn f() {
    'outer: for (i, x) in items {
        loop {
            break 'outer;
        }
    }
    let v = loop {
        break 1
    };
    for x in 0..n {
        continue;
    }
}
