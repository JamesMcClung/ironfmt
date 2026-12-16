#[test]
fn canonical_source_is_returned_unchanged() {
    let src = "fn main() {\n    foo(\n        a,\n        b,\n    );\n}\n";
    assert_eq!(iron::format(src).unwrap(), src);
}

#[test]
fn parse_error_is_reported_with_position() {
    let err = iron::format("fn f( {\n").unwrap_err();
    assert!(!err.errors.is_empty());
    assert_eq!((err.errors[0].0, err.errors[0].1), (1, 6));
    assert!(err.to_string().starts_with("1:6: "));
}
