#![allow(dead_code, unused)]
#[derive(Debug, Clone)]
#[cfg(any(unix, target_os = "linux"))]
#[path = "x.rs"]
#[unsafe(no_mangle)]
#[serde(default, rename_all = "camelCase")]
#[derive(
    Debug,
    Clone,
)]
#[repr(C, align(8))]
struct S;

#[cfg_attr(feature = "a", derive(A, B))]
#[doc = include_str!("x.md")]
#[instrument(skip(self), fields(a = %b))]
#[foo[a,b]]
#[test_case(1,2 => 3)]
enum E {
    #[serde(rename = "a")]
    A,
}
