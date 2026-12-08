use crate::testing::engine::golden::app_name;
use crate::testing::engine::listing::rule_of;
use crate::testing::engine::numbers::coordinate;
use crate::testing::engine::trace_text::{dedupe, without_frame};

#[test]
fn coordinates_as_the_scenario_files_write_them() {
    assert_eq!(coordinate("50%", 480), 240);
    assert_eq!(coordinate("33.3%", 800), 266);
    assert_eq!(coordinate("173", 480), 173);
    assert_eq!(coordinate("-3", 480), -3);
}

#[test]
fn a_rule_is_a_problem_up_to_its_detail() {
    assert_eq!(
        rule_of("[bar] the bar starts at y=7, not 8: text ..."),
        "[bar] the bar starts at y=7, not 8"
    );
    assert_eq!(rule_of("frame 2: [fit] text box 17 px tall"), "frame 2");
    assert_eq!(
        rule_of("differs from x:\n        - a (b)"),
        "differs from x\n        - a "
    );
    assert_eq!(without_frame("frame 12: [text] x"), "[text] x");
    assert_eq!(without_frame("frame x: y"), "frame x: y");
}

#[test]
fn problems_on_every_frame_are_said_once() {
    let problems = dedupe(vec![
        "frame 1: [fit] a".into(),
        "frame 2: [fit] a".into(),
        "frame 2: [fit] b".into(),
    ]);
    assert_eq!(problems, ["frame 1: [fit] a", "frame 2: [fit] b"]);
}

#[test]
fn app_names() {
    assert_eq!(app_name("nook_xpui"), "nook");
    assert_eq!(app_name("_xpui"), "_xpui");
    assert_eq!(app_name("hello"), "hello");
}

#[test]
fn back_is_the_arrow_drawn_or_else_the_way_back_reported() {
    use crate::testing::checks::tests::op;
    use crate::testing::engine::drive::find_back;
    use crate::testing::trace::Frame;
    use crate::testing::trace::described::parse_described;

    let arrow = Frame::new(vec![
        op("line 20,20 - 30,30 w3 c4"),
        op("line 20,40 - 30,30 w3 c4"),
        op("line 20,30 - 44,30 w3 c4"),
    ]);
    assert_eq!(find_back(&arrow, 200), Ok((32, 30)));

    // An xpui bar: its arrow is 1 px rows, and it reports its way back.
    let mut reported = Frame::new(vec![op("line 22,30 - 40,30 w1 c4")]);
    reported.reports =
        vec![parse_described("describe 16,8 176x50 button role=back | How to Play").unwrap()];
    assert_eq!(
        find_back(&reported, 200),
        Ok((41, 33)),
        "its leading square"
    );

    // Not a way back, or below the bar: nothing to tap.
    let mut other = Frame::new(Vec::new());
    other.reports = vec![
        parse_described("describe 16,8 100x50 button style=bordered | New").unwrap(),
        parse_described("describe 16,300 100x50 button role=back | Low").unwrap(),
    ];
    assert!(find_back(&other, 200).is_err());
}
