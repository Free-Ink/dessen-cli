use serde_json::json;

use crate::report::diff::text::text;
use crate::report::diff::{Change, Listed, compare, largest_growth};

fn change(name: &str, before: u64, after: u64) -> Change {
    Change {
        name: name.into(),
        before,
        after,
    }
}

/// A `dsn report --json` document, with attribution when `crates` has any.
fn report(
    code: u64,
    memory: u64,
    largest: &[(&str, u64)],
    crates: &[(&str, u64)],
) -> serde_json::Value {
    let mut document = json!({
        "footprint": {
            "memory": memory, "image": code + 1_000, "code": code, "constants": 1_000,
            "data": 0, "zeroed": 2_000, "stack": 4_096,
            "largest": largest.iter().map(|(name, size)| json!({"name": name, "size": size, "kind": "function"})).collect::<Vec<_>>(),
        },
        "peaks": null,
    });
    if !crates.is_empty() {
        let shares: Vec<_> = crates
            .iter()
            .map(|(name, bytes)| json!({"name": name, "bytes": bytes}))
            .collect();
        document["attribution"] = json!({"crates": shares, "folders": []});
    }
    document
}

#[test]
fn sections_crates_and_symbols_that_moved() {
    let before = report(
        20_000,
        30_000,
        &[("render", 900), ("loop_", 800), ("gone", 100)],
        &[("xpui", 15_000), ("app", 5_000)],
    );
    let after = report(
        20_600,
        30_608,
        &[("render", 1_400), ("loop_", 800), ("new", 300)],
        &[("xpui", 15_500), ("app", 5_100)],
    );
    let movement = compare(&before, &after);
    assert_eq!(
        movement.sections,
        [
            change("asks", 30_000, 30_608),
            change("image", 21_000, 21_600),
            change("code", 20_000, 20_600),
        ]
    );
    assert!(movement.attributed);
    assert_eq!(
        movement.crates,
        [change("xpui", 15_000, 15_500), change("app", 5_000, 5_100)]
    );
    assert_eq!(movement.symbols, [change("render", 900, 1_400)]);
    let listed = |name: &str, size| Listed {
        name: name.into(),
        size,
    };
    assert_eq!(movement.entered, [listed("new", 300)]);
    assert_eq!(movement.left, [listed("gone", 100)]);
    assert_eq!(largest_growth(&movement), 608);
    let shown = text(&movement, "base.json", 10);
    assert!(
        shown.contains("      +608 B    30,000 B -> 30,608 B    asks"),
        "{shown}"
    );
    assert!(
        shown.contains("    new among the largest\n           300 B  new\n"),
        "{shown}"
    );
}

#[test]
fn without_attribution_on_both_sides_only_sections_and_symbols() {
    let before = report(20_000, 30_000, &[], &[]);
    let after = report(19_000, 29_000, &[], &[("xpui", 15_000)]);
    let movement = compare(&before, &after);
    assert!(!movement.attributed && movement.crates.is_empty());
    assert_eq!(largest_growth(&movement), -1_000, "everything shrank");
    assert!(text(&movement, "base.json", 10).contains("both reports need --by"));
    let same = compare(&before, &before);
    assert_eq!(same.sections, Vec::<Change>::new());
    assert!(text(&same, "base.json", 10).contains("no section moved"));
}
