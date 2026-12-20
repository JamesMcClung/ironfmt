#[allow(unused_imports)] // needed
pub use new::*;

#[cfg_attr(miri, ignore)] // slow
#[test]
fn f() {
    #[allow(clippy::indexing_slicing)] // in range
    let input = &s[a..b];
    #[allow(trivial_casts)] // false positive
    unsafe {
        x();
    }
    #[allow(clippy::manual_find)] // faster
    for i in it {
        y(i);
    }
    match v {
        #[expect(clippy::unwrap_used)] // not empty
        1 => x,
        _ => y,
    }
    S {
        #[allow(clippy::indexing_slicing)] // index < x
        byte: search[index],
    };
}

struct S {
    #[allow(dead_code)] // marker
    a: u8,
}

enum E {
    #[allow(dead_code)] // unused
    A,
}

fn g() {
    #[cfg(x)] // custom macro
    m!(a, b);
    #[cfg(x)] // standard macro
    println!("{}", a);
}
