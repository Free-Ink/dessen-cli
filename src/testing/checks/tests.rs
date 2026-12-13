use crate::testing::checks::Size;
use crate::testing::checks::capsules::capsules;
use crate::testing::checks::elements::{
    Elements, compare_elements, elements, elements_text, read_elements,
};
use crate::testing::checks::every_frame::{check_fit, check_screen, check_text};
use crate::testing::checks::standards::{check_actions, check_bar, check_taps};
use crate::testing::trace::ops::parse_op;
use crate::testing::trace::{Frame, Op, Rect, Run};

pub fn op(line: &str) -> Op {
    parse_op(line).unwrap_or_else(|| panic!("unreadable in a test: {line}"))
}

pub fn text(left: i32, top: i32, width: i32, label: &str, height: i32) -> Op {
    op(&format!(
        "text {left},{top} {width}x{height} f0 left c4 m1 ink {left},{top} {width}x{height} | {label}"
    ))
}

/// A text one 18 px line tall.
fn line(left: i32, top: i32, width: i32, label: &str) -> Op {
    text(left, top, width, label, 18)
}

fn fill(left: i32, top: i32, width: i32, height: i32) -> Op {
    op(&format!("fill {left},{top} {width}x{height} c1"))
}

fn problems(ops: Vec<Op>) -> Vec<String> {
    check_text(&Frame::new(ops), (480, 800), &Run::default(), false)
}

#[test]
fn the_text_check() {
    assert_eq!(
        problems(vec![line(10, 10, 100, "Left"), line(110, 10, 100, "Right")]),
        Vec::<String>::new()
    );
    let found = problems(vec![line(400, 10, 81, "Long")]);
    assert!(found.len() == 1 && found[0].contains("past the side"));
    let found = problems(vec![line(-1, 10, 40, "Left")]);
    assert!(found.len() == 1 && found[0].contains("past the side"));
    let found = problems(vec![line(10, 10, 100, "One"), line(60, 20, 100, "Two")]);
    assert!(found.len() == 1 && found[0].contains("'One' at 10,10 and 'Two' at 60,20"));
    // a fill between hides the first; a background drawn first hides nothing
    assert_eq!(
        problems(vec![
            line(10, 10, 100, "Under"),
            fill(0, 0, 480, 100),
            line(10, 10, 100, "Over")
        ]),
        Vec::<String>::new()
    );
    assert_eq!(
        problems(vec![
            fill(0, 0, 480, 100),
            line(10, 10, 100, "One"),
            line(10, 10, 100, "Two")
        ])
        .len(),
        1
    );
    // texts that only touch pass, whichever is drawn first
    assert_eq!(
        problems(vec![line(110, 10, 100, "Right"), line(10, 10, 100, "Left")]),
        Vec::<String>::new()
    );
    // only a fill hides, not a stroke; a fill that does not cover it hides nothing
    assert_eq!(
        problems(vec![
            line(10, 10, 100, "Under"),
            op("stroke 0,0 480x100 w2 c1"),
            line(10, 10, 100, "Over")
        ])
        .len(),
        1
    );
    assert_eq!(
        problems(vec![
            line(10, 10, 100, "Under"),
            fill(0, 0, 50, 100),
            line(10, 10, 100, "Over")
        ])
        .len(),
        1
    );
    // a popup's panel over the lower half of a line hides where the two
    // meet, though the line's top shows above it
    assert_eq!(
        problems(vec![
            line(10, 10, 100, "Price"),
            fill(0, 19, 480, 100),
            line(20, 22, 100, "Downloading")
        ]),
        Vec::<String>::new()
    );
}

fn tall_run() -> Run {
    Run {
        line_heights: [18, 34, 16],
        ..Run::default()
    }
}

const SCREEN: Size = (480, 800);

#[test]
fn the_screen_and_fit_rules() {
    let run = tall_run();
    assert_eq!(
        check_screen(&Frame::new(vec![fill(470, 0, 11, 5)]), SCREEN, &run, false).len(),
        1
    );
    assert_eq!(
        check_screen(
            &Frame::new(vec![fill(470, 0, 10, 5), op("clip -5,-5 9999x9999")]),
            SCREEN,
            &run,
            false
        ),
        Vec::<String>::new()
    );
    // A row a scroll view cuts: only what lands inside its clip counts.
    assert_eq!(
        check_screen(
            &Frame::new(vec![op("clip 0,68 480x692"), fill(398, 760, 62, 42)]),
            SCREEN,
            &run,
            false
        ),
        Vec::<String>::new()
    );
    assert_eq!(
        check_screen(
            &Frame::new(vec![op("clip 0,68 480x9999"), fill(398, 760, 62, 42)]),
            SCREEN,
            &run,
            false
        )
        .len(),
        1,
        "a clip past the screen's edge lets it land off the screen"
    );
    assert_eq!(
        check_fit(
            &Frame::new(vec![text(0, 0, 50, "Small", 17)]),
            SCREEN,
            &run,
            false
        )
        .len(),
        1
    );
    assert_eq!(
        check_fit(
            &Frame::new(vec![text(0, 0, 50, "Fits", 18)]),
            SCREEN,
            &run,
            false
        ),
        Vec::<String>::new()
    );
}

#[test]
fn the_bar_rule() {
    let run = tall_run();
    let bar = op("text 8,8 100x50 f1 left c4 m1 ink 8,8 50x30 | Title");
    let bar_check = |ops: Vec<Op>, pushed| check_bar(&Frame::new(ops), SCREEN, &run, pushed);
    assert_eq!(bar_check(vec![bar.clone()], false), Vec::<String>::new());
    assert_eq!(
        bar_check(
            vec![op("text 8,7 100x50 f1 left c4 m1 ink 8,7 50x30 | Title")],
            false
        )
        .len(),
        1
    );
    assert_eq!(
        bar_check(
            vec![op("text 8,9 100x50 f1 left c4 m1 ink 8,9 50x30 | Title")],
            false
        )
        .len(),
        1
    );
    assert_eq!(
        bar_check(
            vec![op("text 8,8 100x49 f1 left c4 m1 ink 8,8 50x30 | Title")],
            false
        )
        .len(),
        1
    );
    assert_eq!(bar_check(vec![bar.clone()], true).len(), 2); // no back arrow, no rule
    let arrow = [
        op("line 10,20 - 20,30 w3 c4"),
        op("line 10,40 - 20,30 w3 c4"),
        op("line 10,30 - 30,30 w3 c4"),
    ];
    let mut full = vec![bar.clone()];
    full.extend(arrow.iter().cloned());
    full.push(op("fill 8,59 464x1 c4"));
    assert_eq!(bar_check(full, true), Vec::<String>::new());
    let two = vec![
        bar,
        arrow[0].clone(),
        arrow[1].clone(),
        op("fill 8,59 464x1 c4"),
    ];
    assert_eq!(bar_check(two, true).len(), 1); // two strokes are no arrow
}

#[test]
fn the_taps_and_actions_rules() {
    let run = tall_run();
    let (first, second) = (
        op("stroke 10,100 80x50 w2 c4 r25/15"),
        op("stroke 95,100 80x50 w2 c4 r25/15"),
    );
    let (first_label, second_label) = (line(20, 110, 20, "A"), line(105, 110, 20, "B"));
    let taps = |ops: Vec<Op>| check_taps(&Frame::new(ops), SCREEN, &run, false);
    assert_eq!(
        taps(vec![first.clone(), first_label.clone()]),
        Vec::<String>::new()
    );
    assert_eq!(
        taps(vec![
            first.clone(),
            first_label.clone(),
            second,
            second_label
        ])
        .len(),
        1
    );
    assert_eq!(
        taps(vec![
            op("stroke 10,100 80x49 w2 c4 r25/15"),
            first_label.clone()
        ])
        .len(),
        1
    );
    assert_eq!(
        taps(vec![
            first.clone(),
            first_label.clone(),
            op("fill 0,151 480x1 c4")
        ])
        .len(),
        1
    );
    assert_eq!(
        taps(vec![first, first_label.clone(), op("fill 0,152 480x1 c4")]),
        Vec::<String>::new()
    );

    let (solid_first, solid_second) = (
        op("fill 10,100 80x50 c4 r25/15"),
        op("fill 200,100 80x50 c4 r25/15"),
    );
    let actions = |ops: Vec<Op>| check_actions(&Frame::new(ops), SCREEN, &run, false);
    assert_eq!(
        actions(vec![solid_first.clone(), first_label.clone()]),
        Vec::<String>::new()
    );
    let found = actions(vec![
        solid_first,
        first_label,
        solid_second,
        line(210, 110, 20, "B"),
    ]);
    assert!(
        found.len() == 1
            && found[0].contains(
                "2 solid (primary) buttons, over 1: [(10, 100, 80, 50), (200, 100, 80, 50)]"
            )
    );
}

#[test]
fn elements_read_back_as_written() {
    let frame = Frame::new(vec![
        line(10, 10, 50, "A | b"),
        line(10, 40, 50, "A | b"),
        line(70, 10, 30, "C"),
    ]);
    assert_eq!(read_elements(&elements_text(&frame)), elements(&frame));
}

#[test]
fn a_capsule_with_a_label_is_a_button() {
    let frame = Frame::new(vec![
        op("stroke 10,10 80x40 w2 c4 r20/15"),
        line(20, 20, 20, "Go"),
        line(50, 20, 20, "On"),
        op("stroke 100,10 80x40 w2 c4 r5/15"),
        line(110, 20, 20, "Card"),
    ]);
    // The first text inside names it; a box rounded less than half its height is no button.
    let found = capsules(&frame);
    assert!(found.len() == 1 && found[0].label == "Go" && !found[0].solid);
}

#[test]
fn moved_resized_new_and_missing() {
    let key = |label: &str| ("text".to_string(), label.to_string());
    let old: Elements = [
        (key("A"), vec![Rect::new(10, 10, 50, 18)]),
        (key("Gone"), vec![Rect::new(0, 0, 5, 5)]),
    ]
    .into();
    let now: Elements = [
        (key("A"), vec![Rect::new(13, 10, 50, 20)]),
        (key("New"), vec![Rect::new(1, 1, 5, 5)]),
    ]
    .into();
    let moved = compare_elements(&old, &now, 1);
    assert_eq!(
        moved,
        [
            "text 'A' moved +3,+0 (10,10 -> 13,10)",
            "text 'A' resized 50x18 -> 50x20",
            "text 'Gone' is missing (was at 0,0)",
            "text 'New' is new, at 1,1"
        ]
    );
    assert_eq!(compare_elements(&old, &old, 0), Vec::<String>::new());
    let near: Elements = [
        (key("A"), vec![Rect::new(11, 11, 51, 17)]),
        (key("Gone"), vec![Rect::new(0, 0, 5, 5)]),
    ]
    .into();
    assert_eq!(compare_elements(&old, &near, 1), Vec::<String>::new());
}

#[test]
fn a_capsule_is_rounded_by_about_half_its_height_and_solid_only_in_ink() {
    // r19 on a 40 px box: 38 >= 40 - 2, a capsule.
    let found = capsules(&Frame::new(vec![
        op("stroke 10,10 80x40 w2 c4 r19/15"),
        line(20, 20, 20, "Go"),
    ]));
    assert_eq!(found.len(), 1);
    // A rounded fill in white (c1) is a button, but not the primary one.
    let found = capsules(&Frame::new(vec![
        op("fill 10,10 80x40 c1 r20/15"),
        line(20, 20, 20, "Go"),
    ]));
    assert!(found.len() == 1 && !found[0].solid);
}

#[test]
fn a_solid_button_in_a_grey_highlight_is_one_button() {
    // The highlight round a solid button: light grey (c2), 7 px out, a capsule too.
    let frame = Frame::new(vec![
        op("fill 3,93 94x64 c2 r32/15"),
        op("fill 10,100 80x50 c4 r25/15"),
        line(30, 116, 40, "Retry"),
    ]);
    let found = capsules(&frame);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].solid && found[0].label == "Retry");
    assert_eq!(found[0].rect, Rect::new(10, 100, 80, 50));
    let buttons = elements(&frame);
    assert_eq!(buttons[&("button".into(), "Retry".into())].len(), 1);
    let run = tall_run();
    assert_eq!(
        check_taps(&frame, SCREEN, &run, false),
        Vec::<String>::new()
    );
    assert_eq!(
        check_actions(&frame, SCREEN, &run, false),
        Vec::<String>::new()
    );
}

#[test]
fn an_outlined_tag_on_a_grey_highlight_is_one_bordered_button() {
    // The highlight behind an outlined control: in its shape, offset 0.
    let found = capsules(&Frame::new(vec![
        op("fill 10,10 90x40 c2 r20/15"),
        op("stroke 10,10 90x40 w2 c4 r20/15"),
        line(20, 20, 60, "Space Opera"),
    ]));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(!found[0].solid && found[0].label == "Space Opera");
    assert_eq!(found[0].rect, Rect::new(10, 10, 90, 40));
}

#[test]
fn a_grey_highlight_alone_is_no_button() {
    // A focused plain tag: a 24 px grey capsule behind its words, no outline.
    let frame = Frame::new(vec![
        op("fill 198,359 91x24 c2 r12/15"),
        line(206, 362, 75, "Space Opera"),
    ]);
    assert_eq!(capsules(&frame), Vec::new());
    assert_eq!(
        check_taps(&frame, SCREEN, &tall_run(), false),
        Vec::<String>::new()
    );
    // Only a solid light-grey rounded fill is a highlight: a dithered one (a
    // scrim), a dark grey one and a light-grey outline are buttons, as before.
    for other in [
        "fill 198,359 91x24 c2 d r12/15",
        "fill 198,359 91x24 c3 r12/15",
        "stroke 198,359 91x24 w2 c2 r12/15",
    ] {
        let found = capsules(&Frame::new(vec![op(other), line(206, 362, 75, "Tag")]));
        assert_eq!(found.len(), 1, "{other}");
    }
}

#[test]
fn a_rotated_text_needs_no_line_height() {
    let run = tall_run();
    let rotated = op("text 0,0 50x10 f0 left c4 m1 rot1 ink 0,0 50x10 | Up");
    assert!(rotated.rotated);
    assert_eq!(
        check_fit(&Frame::new(vec![rotated]), SCREEN, &run, false),
        Vec::<String>::new()
    );
    assert!(!op("text 0,0 50x18 f0 left c4 m1 bold | B").rotated);
}

#[test]
fn buttons_7_px_apart_are_too_close_8_are_not() {
    let run = tall_run();
    let taps = |second_left: i32| {
        let ops = vec![
            op("stroke 10,100 80x50 w2 c4 r25/15"),
            line(20, 110, 20, "A"),
            op(&format!("stroke {second_left},100 80x50 w2 c4 r25/15")),
            line(second_left + 10, 110, 20, "B"),
        ];
        check_taps(&Frame::new(ops), SCREEN, &run, false).len()
    };
    assert_eq!(taps(97), 1);
    assert_eq!(taps(98), 0);
}
