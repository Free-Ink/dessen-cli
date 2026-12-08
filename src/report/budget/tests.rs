use crate::findings::{Findings, Level};
use crate::report::budget::table::{read, write};
use crate::report::budget::{Budget, Measured, judge};

fn cargo(text: &str) -> toml::Table {
    toml::from_str(text).expect("valid TOML")
}

/// Tally as `dsn report --update-budget` measured it.
fn tally() -> Measured {
    Measured {
        asks: 30_144,
        code: 22_612,
        heap_peak: Some(624),
        stack_peak: Some(2_024),
        heap_room: Some(800),
        stack_room: 2_400,
        test_heap_peak: None,
        test_stack_peak: None,
    }
}

fn judged(budget: Option<&Budget>, measured: &Measured) -> Vec<(Level, String)> {
    let mut findings = Findings::default();
    judge(budget, measured, &mut findings);
    findings
        .list
        .into_iter()
        .filter(|finding| finding.level != Level::Good)
        .map(|finding| (finding.level, finding.message))
        .collect()
}

#[test]
fn the_table_reads_its_numbers() {
    let budget = read(&cargo(
        "[package]\nname = \"tally\"\n\n[package.metadata.dessen.budget]\n\
         asks = 30144\ncode = 22612\nheap_peak = 624\nstack_peak = 2024\nslack = 256\n",
    ))
    .unwrap();
    assert_eq!(
        budget,
        Some(Budget {
            asks: Some(30_144),
            code: Some(22_612),
            heap_peak: Some(624),
            stack_peak: Some(2_024),
            slack: 256,
        })
    );
    assert_eq!(read(&cargo("[package]\nname = \"tally\"\n")).unwrap(), None);
    let some = read(&cargo("[package.metadata.dessen.budget]\ncode = 100\n"))
        .unwrap()
        .unwrap();
    assert_eq!((some.code, some.asks, some.slack), (Some(100), None, 0));
}

#[test]
fn a_table_with_a_wrong_key_or_value_is_refused() {
    let unknown = read(&cargo("[package.metadata.dessen.budget]\nheap = 100\n")).unwrap_err();
    assert_eq!(
        unknown.to_string(),
        "[package.metadata.dessen.budget] has heap: its keys are asks, code, heap_peak, stack_peak, slack"
    );
    let negative = read(&cargo("[package.metadata.dessen.budget]\ncode = -1\n")).unwrap_err();
    assert!(
        negative
            .to_string()
            .contains("code is not a number of bytes"),
        "{negative}"
    );
    let text = read(&cargo("[package.metadata.dessen.budget]\ncode = \"big\"\n")).unwrap_err();
    assert!(
        text.to_string().contains("code is not a number of bytes"),
        "{text}"
    );
}

#[test]
fn within_the_budget_and_its_slack_passes() {
    let budget = Budget::of(&tally(), 256);
    assert_eq!(judged(Some(&budget), &tally()), []);
    let grown = Measured {
        code: 22_612 + 256,
        ..tally()
    };
    assert_eq!(judged(Some(&budget), &grown), [], "up to the slack is fine");
}

#[test]
fn past_the_budget_and_its_slack_fails() {
    let budget = Budget::of(&tally(), 256);
    let grown = Measured {
        code: 22_612 + 257,
        heap_peak: Some(624 + 300),
        heap_room: Some(1_200),
        ..tally()
    };
    assert_eq!(
        judged(Some(&budget), &grown),
        [
            (
                Level::Error,
                "code is 22,869 B, over its budget of 22,612 B plus 256 B slack".to_string()
            ),
            (
                Level::Error,
                "heap_peak is 924 B, over its budget of 624 B plus 256 B slack".to_string()
            ),
        ]
    );
}

#[test]
fn the_heap_and_stack_are_held_to_their_peaks() {
    // 10 % over the peak at least: 2,024 + 203 = 2,227 B.
    let tight = Measured {
        stack_room: 2_226,
        ..tally()
    };
    assert_eq!(
        judged(None, &tight),
        [(
            Level::Error,
            "dessen::stack! leaves 2,226 B, 9 % over its peak of 2,024 B (at least 10 %)"
                .to_string()
        )]
    );
    let mut findings = Findings::default();
    judge(None, &tight, &mut findings);
    let hint = findings
        .list
        .iter()
        .find_map(|finding| finding.hint.clone());
    assert_eq!(hint.as_deref(), Some("raise it to 2,240 B or more"));
    // More than 50 % over: a warning, with a size about 25 % over.
    let loose = Measured {
        heap_room: Some(2_048),
        ..tally()
    };
    assert_eq!(
        judged(None, &loose),
        [(
            Level::Warning,
            "dessen::heap! leaves 2,048 B, 228 % over its peak of 624 B (more than 50 %)"
                .to_string()
        )]
    );
    // Room the test build needs is not too much.
    let for_tests = Measured {
        heap_room: Some(1_232),
        test_heap_peak: Some(1_120),
        ..tally()
    };
    assert_eq!(judged(None, &for_tests), []);
    let past_tests = Measured {
        heap_room: Some(2_048),
        test_heap_peak: Some(1_120),
        ..tally()
    };
    let mut findings = Findings::default();
    judge(None, &past_tests, &mut findings);
    let warning = findings
        .list
        .iter()
        .find(|finding| finding.level == Level::Warning)
        .unwrap();
    assert_eq!(
        warning.message,
        "dessen::heap! leaves 2,048 B, 228 % over its peak of 624 B, the test build's 1,120 B (more than 50 %)"
    );
    assert_eq!(warning.hint.as_deref(), Some("lower it to about 1,232 B"));
    // A heap the walks never use.
    let unused = Measured {
        heap_peak: Some(0),
        ..tally()
    };
    assert_eq!(judged(None, &unused)[0].0, Level::Warning);
    // No walks: nothing to hold the heap and stack to.
    let unmeasured = Measured {
        heap_peak: None,
        stack_peak: None,
        heap_room: Some(60_000),
        ..tally()
    };
    assert_eq!(judged(None, &unmeasured), []);
}

#[test]
fn the_table_is_added_at_the_end() {
    let budget = Budget::of(&tally(), 256);
    let written = write("[package]\nname = \"tally\"\n", &budget);
    assert!(
        written.ends_with(
            "[package.metadata.dessen.budget]\nasks = 30144\ncode = 22612\nheap_peak = 624\n\
             stack_peak = 2024\nslack = 256\n"
        ),
        "{written}"
    );
    assert_eq!(read(&cargo(&written)).unwrap(), Some(budget));
}

#[test]
fn the_table_is_rewritten_in_place_keeping_the_rest() {
    let before = "[package]\nname = \"tally\"\n\n[package.metadata.dessen.budget]\n\
                  asks = 1  # the header's\nslack = 64\n\n[profile.release]\nlto = true\n";
    let budget = Budget::of(&tally(), 64);
    let written = write(before, &budget);
    assert_eq!(
        written,
        "[package]\nname = \"tally\"\n\n[package.metadata.dessen.budget]\n\
         asks = 30144  # the header's\nslack = 64\ncode = 22612\nheap_peak = 624\n\
         stack_peak = 2024\n\n[profile.release]\nlto = true\n"
    );
    assert_eq!(read(&cargo(&written)).unwrap(), Some(budget));
}
