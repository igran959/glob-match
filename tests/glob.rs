use gmatch::{expand_braces, matches, matches_path, GlobError};

#[test]
fn expands_brace_alternatives() {
    let expanded = expand_braces("src/{main,lib}.rs").unwrap();
    assert_eq!(expanded, vec!["src/lib.rs", "src/main.rs"]);
}

#[test]
fn expands_nested_braces() {
    let expanded = expand_braces("src/{a,{b,c}}/*.rs").unwrap();
    assert_eq!(expanded, vec!["src/a/*.rs", "src/b/*.rs", "src/c/*.rs"]);
}

#[test]
fn double_star_matches_zero_segments() {
    assert!(matches("src/**/*.rs", "src/lib.rs").unwrap());
}

#[test]
fn double_star_matches_nested_segments() {
    assert!(matches("src/**/*.rs", "src/a/b/lib.rs").unwrap());
}

#[test]
fn question_mark_matches_one_character() {
    assert!(matches_path("src/?.rs", "src/a.rs").unwrap());
    assert!(!matches_path("src/?.rs", "src/ab.rs").unwrap());
}

#[test]
fn character_classes_match_and_negate() {
    assert!(matches_path("src/[ab].rs", "src/a.rs").unwrap());
    assert!(!matches_path("src/[!ab].rs", "src/a.rs").unwrap());
    assert!(matches_path("src/[a-c].rs", "src/b.rs").unwrap());
}

#[test]
fn empty_pattern_is_rejected() {
    assert_eq!(matches("", "src/lib.rs").unwrap_err(), GlobError::EmptyPattern);
}

#[test]
fn unclosed_brace_is_rejected() {
    assert_eq!(expand_braces("src/{a,b").unwrap_err(), GlobError::UnclosedBrace);
}

#[test]
fn unclosed_class_is_rejected() {
    assert_eq!(matches_path("src/[abc", "src/a").unwrap_err(), GlobError::UnclosedClass);
}
