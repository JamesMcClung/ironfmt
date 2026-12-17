struct S {
    /// doc
    #[serde(x)]
    pub a: u8,
}
struct T { #[a] x: u8 }
struct U {
    #[a]
    x: u8
}
enum E { #[default] A, B }
