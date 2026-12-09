use gmatch::matches_path;

#[test]
fn ranges_are_inclusive() {
    assert!(matches_path("src/[a-c].rs", "src/c.rs").unwrap());
}

#[test]
fn negated_class_rejects_member() {
    assert!(!matches_path("src/[!ab].rs", "src/a.rs").unwrap());
}
