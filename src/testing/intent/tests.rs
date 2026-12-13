//! Tests of the hand-written checks (`intent`). Each relation is shown to
//! hold where it should and to fail where it should not, so a broken
//! predicate fails here.

use crate::testing::checks::tests::{op, text};
use crate::testing::intent::Thing;
use crate::testing::intent::judge::run_check;
use crate::testing::intent::parse::parse_check;
use crate::testing::intent::things::things;
use crate::testing::trace::described::parse_described;
use crate::testing::trace::{Frame, Op};

fn check_on(check: &str, frame: &Frame) -> Result<(), String> {
    let parsed = parse_check(check).map_err(|problem| format!("unreadable: {problem}"))?;
    run_check(&parsed, &things(frame), &mut Vec::new())
}

fn problem(check: &str, frame: &Frame) -> String {
    check_on(check, frame).err().unwrap_or_default()
}

fn boxed(left: i32, top: i32, width: i32, height: i32, label: &str) -> Op {
    text(left, top, width, label, height)
}

fn cases(frame: &Frame, cases: &[(&str, bool)]) {
    for (check, holds) in cases {
        let result = check_on(check, frame);
        assert!(
            !result
                .as_ref()
                .is_err_and(|problem| problem.starts_with("unreadable")),
            "check {check}: {result:?}"
        );
        assert_eq!(result.is_ok(), *holds, "check {check}: {result:?}");
    }
}

#[test]
fn every_relation_holds_and_fails() {
    // Dune at 0,0 100x20; Hyperion at 0,30 100x20 (below it); Side at 120,0 (right of Dune).
    let frame = Frame::new(vec![
        boxed(0, 0, 100, 20, "Dune"),
        boxed(0, 30, 100, 20, "Hyperion"),
        boxed(120, 0, 50, 20, "Side"),
    ]);
    cases(
        &frame,
        &[
            ("\"Hyperion\" below \"Dune\"", true),
            ("\"Dune\" below \"Hyperion\"", false),
            ("\"Dune\" above \"Hyperion\"", true),
            ("\"Hyperion\" above \"Dune\"", false),
            ("\"Dune\" left of \"Side\"", true),
            ("\"Side\" left of \"Dune\"", false),
            ("\"Side\" right of \"Dune\"", true),
            ("\"Dune\" right of \"Side\"", false),
            ("\"Dune\" in one row with \"Side\"", true),
            ("\"Dune\" in one row with \"Hyperion\"", false),
            ("\"Dune\" in one column with \"Hyperion\"", true),
            ("\"Dune\" in one column with \"Side\"", false),
            ("\"Dune\" aligned left with \"Hyperion\"", true),
            ("\"Dune\" aligned left with \"Side\"", false),
            ("\"Dune\" aligned right with \"Hyperion\"", true),
            ("\"Dune\" aligned right with \"Side\"", false),
            ("\"Dune\" aligned top with \"Side\"", true),
            ("\"Dune\" aligned top with \"Hyperion\"", false),
            ("\"Dune\" aligned bottom with \"Side\"", true),
            ("\"Dune\" aligned bottom with \"Hyperion\"", false),
            ("\"Dune\" centered with \"Hyperion\"", true),
            ("\"Dune\" centered with \"Side\"", false),
            ("not \"Dune\" below \"Hyperion\"", true),
            ("not \"Hyperion\" below \"Dune\"", false),
            ("\"Dune\" is shown", true),
            ("\"Gone\" is shown", false),
            ("\"Gone\" is missing", true),
            ("\"Dune\" is missing", false),
            ("\"Dune\" is font=small bold=no", true),
            ("\"Dune\" is font=body", false),
            ("text \"Dune\" is shown", true),
            ("button \"Dune\" is shown", false),
        ],
    );
}

#[test]
fn the_edges_touching_counts_overlapping_does_not_aligned_allows_1_px() {
    let edges = Frame::new(vec![
        boxed(0, 0, 100, 20, "Dune"),
        boxed(0, 20, 100, 20, "Under"),
        boxed(0, 10, 100, 20, "Over"),
        boxed(100, 0, 50, 20, "Next"),
        boxed(90, 0, 50, 20, "Into"),
        boxed(1, 40, 100, 21, "Nudged"),
        boxed(2, 70, 98, 18, "Moved"),
        boxed(300, 19, 40, 20, "Low"),
        boxed(150, 100, 2, 2, "Dot"),
        boxed(100, 200, 150, 20, "Wide"),
        boxed(400, 0, 40, 40, "Tall"),
    ]);
    cases(
        &edges,
        &[
            ("\"Under\" below \"Dune\"", true),
            ("\"Over\" below \"Dune\"", false),
            ("\"Dune\" above \"Under\"", true),
            ("\"Dune\" above \"Over\"", false),
            ("\"Dune\" left of \"Next\"", true),
            ("\"Dune\" left of \"Into\"", false),
            ("\"Next\" right of \"Dune\"", true),
            ("\"Into\" right of \"Dune\"", false),
            ("\"Dune\" aligned left with \"Nudged\"", true),
            ("\"Dune\" aligned left with \"Moved\"", false),
            ("\"Dune\" aligned right with \"Nudged\"", true),
            ("\"Under\" aligned right with \"Into\"", false),
            ("\"Moved\" aligned right with \"Dune\"", true),
            ("\"Dune\" aligned top with \"Into\"", true),
            ("\"Dune\" aligned top with \"Low\"", false),
            ("\"Dune\" aligned bottom with \"Into\"", true),
            ("\"Under\" aligned bottom with \"Nudged\"", false),
            ("\"Dune\" centered with \"Nudged\"", true),
            ("\"Dune\" centered with \"Moved\"", true),
            ("\"Dune\" centered with \"Into\"", false),
            ("\"Dune\" in one row with \"Low\"", false),
            ("\"Low\" in one row with \"Dune\"", false),
            ("\"Dune\" in one row with \"Over\"", false),
            ("\"Dune\" in one row with \"Into\"", true),
            ("\"Dot\" in one column with \"Dune\"", false),
            ("\"Dune\" in one column with \"Next\"", false),
            ("\"Under\" in one column with \"Over\"", true),
            ("\"Dot\" in one column with \"Wide\"", false),
            ("\"Wide\" in one column with \"Dot\"", false),
            ("\"Dune\" aligned bottom with \"Tall\"", false),
            ("\"Dune\" aligned top with \"Tall\"", true),
            ("\"Tall\" at least as tall as \"Dune\"", true),
            ("\"Dune\" at least as tall as \"Under\"", true),
            ("\"Moved\" at least as tall as \"Dune\"", false),
            ("\"Dune\" at least as wide as \"Under\"", true),
            ("\"Tall\" at least as wide as \"Dune\"", false),
        ],
    );
}

#[test]
fn inside_in_a_box_not_out_of_it() {
    // Things are texts, buttons and reports; a plain stroke is none, so use a reported panel.
    let mut panel = Frame::new(vec![
        op("stroke 0,0 200x100 w1 c4"),
        boxed(10, 10, 50, 20, "In"),
        boxed(150, 90, 60, 20, "Out"),
    ]);
    panel
        .reports
        .push(parse_described("describe 0,0 200x100 group | Panel").unwrap());
    assert_eq!(check_on("\"In\" inside group \"Panel\"", &panel), Ok(()));
    assert!(check_on("\"Out\" inside group \"Panel\"", &panel).is_err());
    panel
        .reports
        .push(parse_described("describe 0,0 60x30 group | Edge").unwrap());
    assert_eq!(check_on("\"In\" inside group \"Edge\"", &panel), Ok(())); // touching its right and bottom edges
    assert!(check_on("group \"Panel\" inside group \"Edge\"", &panel).is_err());
}

#[test]
fn failures_read_like_the_check() {
    let frame = Frame::new(vec![
        boxed(0, 0, 100, 20, "Dune"),
        boxed(0, 30, 100, 20, "Hyperion"),
        boxed(120, 0, 50, 20, "Side"),
    ]);
    assert_eq!(
        problem("\"Dune\" below \"Hyperion\"", &frame),
        "\"Dune\" is not below \"Hyperion\": 0 < 50"
    );
    assert_eq!(
        problem("not \"Hyperion\" below \"Dune\"", &frame),
        "\"Hyperion\" is below \"Dune\": 30 >= 20"
    );
    assert_eq!(
        problem("\"Dune\" is font=body", &frame),
        "\"Dune\" is not font=body: it is font=small"
    );
    assert!(problem("\"Dune\" is colour=red", &frame).contains("has no colour"));
    assert!(
        problem("\"Gone\" below \"Dune\"", &frame)
            .contains("\"Gone\" is not on the screen (it shows text 'Dune', ")
    );
    assert_eq!(
        problem("not \"Dune\" is shown", &frame),
        "\"Dune\" is on the screen, at 0,0 100x20"
    );
}

#[test]
fn a_report_is_a_thing_with_its_properties_named_before_a_text() {
    let mut reported = Frame::new(vec![boxed(10, 10, 50, 20, "Wi-Fi")]);
    reported.reports.push(
        parse_described("describe 0,0 200x40 toggle state=on mode=two%20words | Wi-Fi").unwrap(),
    );
    assert_eq!(check_on("\"Wi-Fi\" is state=on", &reported), Ok(()));
    assert_eq!(
        check_on("toggle \"Wi-Fi\" is mode=\"two words\"", &reported),
        Ok(())
    );
    assert_eq!(
        check_on("text \"Wi-Fi\" inside toggle \"Wi-Fi\"", &reported),
        Ok(())
    );
    assert!(
        problem("\"Wi-Fi\" is state=off", &reported).contains("is not state=off: it is state=on")
    );
    assert_eq!(check_on("toggle is state=on", &reported), Ok(())); // a kind alone, when there is one
}

#[test]
fn several_of_one_n_in_reading_order_else_said() {
    let twice = Frame::new(vec![boxed(0, 40, 10, 10, "0"), boxed(0, 0, 10, 10, "0")]);
    assert_eq!(check_on("\"0\" is shown", &twice), Ok(()));
    assert!(
        problem("\"0\" below \"0\" #1", &twice)
            .contains("is 2 things on the screen: add #1 to #2, or a kind")
    );
    assert_eq!(check_on("\"0\" #2 below \"0\" #1", &twice), Ok(()));
    assert!(check_on("\"0\" #1 below \"0\" #2", &twice).is_err());
    assert!(problem("\"0\" #3 is shown", &twice).contains("is not on the screen"));
}

#[test]
fn a_highlighted_solid_button_is_one_thing() {
    // The grey highlight round a focused solid button names no second button.
    let focused = Frame::new(vec![
        op("fill 3,93 94x64 c2 r32/15"),
        op("fill 10,100 80x50 c4 r25/15"),
        boxed(30, 116, 40, 18, "Retry"),
    ]);
    assert_eq!(
        check_on("button \"Retry\" is style=prominent", &focused),
        Ok(())
    );
}

#[test]
fn a_buttons_label_names_the_button_first() {
    let button = Frame::new(vec![
        op("fill 0,0 80x40 c4 r20/15"),
        boxed(10, 10, 40, 20, "New"),
    ]);
    assert_eq!(check_on("\"New\" is style=prominent", &button), Ok(()));
    assert_eq!(check_on("text \"New\" inside \"New\"", &button), Ok(()));
}

#[test]
fn a_reported_text_or_button_the_draw_calls_show_too_is_one_thing() {
    let mut merged = Frame::new(vec![
        boxed(10, 12, 40, 16, "Wi-Fi"),
        op("fill 0,40 80x40 c4 r20/15"),
        boxed(20, 50, 30, 20, "Go"),
        boxed(300, 300, 40, 16, "Far"),
    ]);
    for line in [
        "describe 8,8 60x24 text font=body role=status | Wi-Fi",
        "describe 0,40 80x40 button style=prominent focused=yes | Go",
        "describe 0,0 20x20 text | Far", // nowhere near the drawn "Far": two things
    ] {
        merged.reports.push(parse_described(line).unwrap());
    }
    let one: Vec<Thing> = things(&merged);
    let count = |kind: &str, label: &str| {
        one.iter()
            .filter(|thing| thing.kind == kind && thing.label == label)
            .count()
    };
    assert!(count("text", "Wi-Fi") == 1 && count("button", "Go") == 1 && count("text", "Far") == 2);
    // the report's properties, then the drawn one's
    assert_eq!(
        check_on("text \"Wi-Fi\" is role=status font=body bold=no", &merged),
        Ok(())
    );
    assert_eq!(
        check_on("button \"Go\" is focused=yes style=prominent", &merged),
        Ok(())
    );
    for thing in one.iter().filter(|thing| thing.label == "Wi-Fi") {
        assert!(thing.reported && thing.rect.left == 10 && thing.rect.width == 40); // where its ink is
    }
    // Without a kind, the button comes before the text on it, reported or not.
    assert_eq!(check_on("\"Go\" is focused=yes", &merged), Ok(()));
    merged
        .reports
        .push(parse_described("describe 20,50 30x20 text | Go").unwrap());
    assert_eq!(check_on("\"Go\" is focused=yes", &merged), Ok(()));
    assert_eq!(
        check_on("text \"Go\" inside button \"Go\"", &merged),
        Ok(())
    );
}

#[test]
fn checks_that_do_not_read_say_why() {
    let says = |check: &str, part: &str| {
        let problem = parse_check(check).err().unwrap_or_default();
        assert!(problem.contains(part), "{check}: {problem}");
    };
    says("\"Dune\" near \"Side\"", "unknown relation near");
    says("\"Dune\"", "say what to check");
    says("is shown", "name a thing");
    says("\"Dune\" is", "is what?");
    says("\"Dune\" is bold", "is takes key=value");
    says("\"Dune\" below \"Side\" extra", "unexpected extra");
    says("\"Dune #0", "unbalanced quotes");
    says("\"Dune\" #0 is shown", "is not a place");
}

#[test]
fn a_place_is_only_given_among_several() {
    let one = things(&Frame::new(vec![boxed(0, 0, 10, 10, "A")]));
    assert_eq!(one[0].rank, 0);
    assert_eq!(one[0].name(), "text 'A'");
    let two = things(&Frame::new(vec![
        boxed(0, 40, 10, 10, "A"),
        boxed(0, 0, 10, 10, "A"),
    ]));
    assert_eq!((two[0].rank, two[1].rank), (2, 1));
}

#[test]
fn without_a_kind_a_report_comes_before_a_drawn_button() {
    let mut frame = Frame::new(vec![
        op("stroke 0,0 80x40 w2 c4 r20/15"),
        boxed(10, 10, 40, 20, "Go"),
    ]);
    frame
        .reports
        .push(parse_described("describe 200,0 80x40 toggle state=on | Go").unwrap());
    assert_eq!(check_on("\"Go\" is state=on", &frame), Ok(()));
}

#[test]
fn in_one_row_a_middle_on_the_others_top_counts() {
    // A's middle (11) is inside B (0..20); B's middle (10) is A's top: one row.
    let frame = Frame::new(vec![boxed(0, 10, 40, 2, "A"), boxed(100, 0, 40, 20, "B")]);
    assert_eq!(check_on("\"A\" in one row with \"B\"", &frame), Ok(()));
}
