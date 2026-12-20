#[test]
fn canonical_source_is_returned_unchanged() {
    let src = "fn main() {\n    foo(\n        a,\n        b,\n    );\n}\n";
    assert_eq!(ironfmt::format(src).unwrap(), src);
}

#[test]
fn parse_error_is_reported_with_position() {
    let err = ironfmt::format("fn f( {\n").unwrap_err();
    assert!(!err.errors.is_empty());
    assert_eq!((err.errors[0].0, err.errors[0].1), (1, 6));
    assert!(err.to_string().starts_with("1:6: "));
}

#[test]
fn crlf_with_comments_and_multiline_strings() {
    let src = "// c\r\nfn f() {\r\n    let s = \"a\r\nb\"; /* x\r\n */\r\n}\r\n";
    assert_eq!(
        ironfmt::format(src).unwrap(),
        "// c\nfn f() {\n    let s = \"a\nb\"; /* x\n */\n}\n"
    );
}

#[test]
fn deeply_nested_one_line_blocks_format_quickly() {
    // Each one-line check renders its subtree; without caching this is
    // exponential in nesting depth (depth 12 took minutes).
    let mut ifs = String::from("1");
    let mut closures = String::from("a");
    for _ in 0..14 {
        ifs = format!("if a {{ {ifs} }} else {{ 1 }}");
        closures = format!("|a| {{ {closures} }}");
    }
    let src = format!("fn f() {{\n    let x = {ifs};\n    let y = {closures};\n}}\n");
    let start = std::time::Instant::now();
    let out = ironfmt::format(&src).unwrap();
    assert!(start.elapsed().as_secs() < 5, "took {:?}", start.elapsed());
    assert_eq!(out, src);
}

#[test]
fn many_attributed_fields_format_quickly() {
    // Whether a field's attributes stay inline depends on its whole list;
    // deciding that per field was quadratic (20k variants: minutes).
    let mut src = String::from("enum E {\n");
    for i in 0..20_000 {
        src.push_str(&format!("    /// d\n    #[a]\n    V{i},\n"));
    }
    src.push_str("}\n");
    let start = std::time::Instant::now();
    let out = ironfmt::format(&src).unwrap();
    assert!(start.elapsed().as_secs() < 5, "took {:?}", start.elapsed());
    assert_eq!(out, src);
}

#[test]
fn many_and_nested_macros_format_quickly() {
    // Each macro's contents are parsed separately; nested one-line checks
    // must reuse those parses rather than re-parse at every level.
    let mut nested = String::from("1");
    for _ in 0..12 {
        nested = format!("vec![|x| {{ {nested} }}]");
    }
    let mut src = format!("fn f() {{\n    let v = {nested};\n");
    for i in 0..10_000 {
        src.push_str(&format!("    println!(\"{{}}\", {i});\n"));
    }
    src.push_str("}\n");
    let start = std::time::Instant::now();
    let out = ironfmt::format(&src).unwrap();
    assert!(start.elapsed().as_secs() < 5, "took {:?}", start.elapsed());
    assert_eq!(out, src);
}
