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
