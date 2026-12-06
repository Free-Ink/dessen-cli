use crate::testing::text::diff::unified_diff;
use crate::testing::text::repr::{repr, repr_list};
use crate::testing::text::split::{shell_split, split_lines};

fn strings(texts: &[&str]) -> Vec<String> {
    texts.iter().map(ToString::to_string).collect()
}

#[test]
fn repr_quotes_as_python_does() {
    assert_eq!(repr("plain"), "'plain'");
    assert_eq!(repr("it's"), "\"it's\"");
    assert_eq!(repr("both ' and \""), "'both \\' and \"'");
    assert_eq!(repr("tab\tnbsp\u{a0}café"), "'tab\\tnbsp\\xa0café'");
    assert_eq!(repr_list(&["a", "b"]), "['a', 'b']");
}

#[test]
fn shlex_split() {
    let words = shell_split("a @\"Keep Playing\" 'x y' b\\ c \"q\\\"\"").unwrap();
    assert_eq!(words, strings(&["a", "@Keep Playing", "x y", "b c", "q\""]));
    assert!(shell_split("\"open").is_none());
}

#[test]
fn a_unified_diff_with_no_context() {
    let diff = unified_diff(
        &strings(&["a", "b", "c", "d"]),
        &strings(&["a", "B", "c", "d", "e"]),
        "golden",
        "now",
    );
    assert_eq!(
        diff,
        strings(&[
            "--- golden",
            "+++ now",
            "@@ -2 +2 @@",
            "-b",
            "+B",
            "@@ -4,0 +5 @@",
            "+e"
        ])
    );
    assert_eq!(
        unified_diff(&strings(&["a"]), &strings(&["a"]), "golden", "now"),
        Vec::<String>::new()
    );
}

#[test]
fn splitlines() {
    assert_eq!(
        split_lines("a\r\nb\rc\n\nd"),
        strings(&["a", "b", "c", "", "d"])
    );
    assert_eq!(split_lines(""), Vec::<String>::new());
}

#[test]
fn a_soft_hyphen_is_shown_as_its_code() {
    assert_eq!(repr("a\u{ad}b"), "'a\\xadb'");
}

#[test]
fn short_inputs_keep_their_repeated_lines() {
    // difflib junks popular lines only from 200 lines on.
    let diff = unified_diff(
        &strings(&["x", "x", "y"]),
        &strings(&["x", "x", "z"]),
        "golden",
        "now",
    );
    assert_eq!(
        diff,
        strings(&["--- golden", "+++ now", "@@ -3 +3 @@", "-y", "+z"])
    );
    // Python's difflib, unpatched, on an input a lower threshold would change.
    let diff = unified_diff(
        &strings(&["x"]),
        &strings(&["y", "x", "x"]),
        "golden",
        "now",
    );
    let python = [
        "--- golden",
        "+++ now",
        "@@ -0,0 +1 @@",
        "+y",
        "@@ -1,0 +3 @@",
        "+x",
    ];
    assert_eq!(diff, strings(&python));
}
