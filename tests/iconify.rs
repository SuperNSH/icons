#![cfg(feature = "iconify")]

use supernsh_icons::iconify::{
    IconifySet, Resolved, resolve_all, resolve_name, rust_const, rust_name, ts_name,
};

#[test]
fn resolves_as_the_tsx_side_and_iconify_do() {
    let set = IconifySet::parse(include_str!("../cli/tests/fixtures/transforms.json"))
        .expect("the fixture");
    let expected: Vec<Resolved> = serde_json::from_str(include_str!(
        "../cli/tests/fixtures/transforms.expected.json"
    ))
    .expect("the expected icons");
    assert_eq!(resolve_all(&set).expect("aliases"), expected);
}

#[test]
fn names_are_the_tsx_side_s() {
    assert_eq!(ts_name("fa7-solid", "arrow-left"), "fa7SolidArrowLeft");
    assert_eq!(ts_name("lucide", "1k"), "lucide1k");
    assert_eq!(rust_name("fa7-solid", "arrow-left"), "FA7_SOLID_ARROW_LEFT");
    assert_eq!(rust_name("4x", "a"), "I_4X_A");
    assert_eq!(rust_const("1k"), "I_1K");
}

#[test]
fn a_broken_alias_is_an_error_that_names_it() {
    let set = IconifySet::parse(
        r#"{"prefix":"x","icons":{},"aliases":{"a":{"parent":"b"},"b":{"parent":"a"}}}"#,
    )
    .expect("a set");
    assert_eq!(
        resolve_name(&set, "a").unwrap_err().to_string(),
        "alias `a` loops or nests too deep"
    );
}
