#![cfg_attr(not(feature = "std"), no_std)]
#[cfg(unix)]
#[cfg(all())]
#[cfg(any(
    unix,
    windows,
))]
#[allow(clippy::a, clippy::b)]
#[cfg_attr(x, allow(a), deny(b))]
#[deprecated(since = "1.0", note = "use g")]
#[doc(hidden)]
#[a::b(c)]
#[allow(a /* why */, b)]
#[cfg(any(a, // c
    b))]
fn f() {
    #![allow(x)]
    #[allow(unused)]
    let x = 1;
}
