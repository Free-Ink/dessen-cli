use crate::testing::trace::described::{parse_described, unescape_value};
use crate::testing::trace::ops::parse_op;
use crate::testing::trace::reading::{Reader, read_run};
use crate::testing::trace::{Op, Rect, Run};

fn op(line: &str) -> Op {
    parse_op(line).unwrap_or_else(|| panic!("unreadable in a test: {line}"))
}

#[test]
fn every_kind_of_draw_call_reads() {
    assert_eq!(op("fill 1,2 3x4 c4 d r2/15").radius, 2);
    assert_eq!(op("stroke 1,2 3x4 w2 c3").width, 2);
    assert_eq!(op("line 10,10 - 20,10 w3 c4").rect, Rect::new(9, 9, 13, 3));
    assert_eq!(
        op("triangle 0,0 10,0 5,8 c4 d").rect,
        Rect::new(0, 0, 11, 9)
    );
    assert_eq!(op("bitmap 0,0 10x10 src 5x5 m1 c4 rot1").kind, "bitmap");
    let text = op("text 1,2 30x18 f1 right c4 m2 bold rot1 ink 5,2 20x18 | A | b");
    assert!(
        text.rotated
            && text.has_ink
            && text.text == "A | b"
            && text.font == 1
            && text.align == "right"
    );
}

#[test]
fn a_report_reads_back_values_unescaped_the_label_the_rest() {
    let report =
        parse_described("describe 1,2 3x4 button style=prominent note=a%20b%7Cc%25 | Go | x")
            .unwrap();
    assert!(
        report.kind == "button"
            && report.label == "Go | x"
            && report.rect == Rect::new(1, 2, 3, 4)
            && report.props.len() == 2
    );
    assert_eq!(report.prop("note"), Some("a b|c%"));
    assert_eq!(report.prop("colour"), None);
    let report = parse_described("describe 0,0 1x1 rule | ").unwrap();
    assert!(report.label.is_empty() && report.props.is_empty());
    assert!(parse_described("describe 0,0 1x1 rule novalue | x").is_none());
    assert_eq!(unescape_value("%20"), " ");
    assert_eq!(unescape_value("%2"), "%2");
    let lines: Vec<String> = [
        "describe 0,0 1x1 rule | ",
        "refresh",
        "describe 0,0 2x2 text | A",
    ]
    .map(String::from)
    .to_vec();
    let run = read_run(&lines).unwrap();
    assert!(
        run.frames.len() == 1 && run.frames[0].reports.len() == 1 && run.pending_reports.len() == 1
    );
}

#[test]
fn kinds_and_keys_are_the_runners_words() {
    let report = parse_described("describe 0,0 9x9 tab-bar row-states=met,short | x").unwrap();
    assert!(report.kind == "tab-bar" && report.props[0].0 == "row-states");
    assert!(parse_described("describe 0,0 9x9 Tab | x").is_none());
    assert!(parse_described("describe 0,0 9x9 x Key=1 | x").is_none());
}

#[test]
fn a_text_without_ink_is_8_px_a_character() {
    assert_eq!(
        op("text 0,0 100x18 f0 center c4 m1 | abc").words(),
        Rect::new(38, 0, 24, 18)
    );
}

#[test]
fn anything_else_is_refused() {
    assert!(parse_op("fill 1,2 3x4").is_none());
    assert!(parse_op("blur 1,2 3x4 c4").is_none());
    assert!(parse_op("text 1,2 3x4 f0 left c4 m1 ink 1,2 3x4 no bar").is_none());
    assert!(parse_op("fill 1,2 3x4 c4 extra").is_none());
    assert!(parse_op("fill 1234567890,2 3x4 c4").is_none());
}

#[test]
fn a_run_frames_notes_what_was_never_refreshed() {
    let lines: Vec<String> = [
        "# line heights 18 34 43",
        "fill 0,0 1x1 c4",
        "refresh",
        "fill 0,0 2x2 c4",
        "[exit 0]",
    ]
    .map(String::from)
    .to_vec();
    let run = read_run(&lines).unwrap();
    assert!(
        run.frames.len() == 1
            && run.pending.len() == 1
            && run.line_of(1) == 34
            && run.ending() == "[exit 0]"
    );
    let fault = Run {
        err: "FAULT at 0x00000000 (pc 0x00000010)\n".into(),
        ..Run::default()
    };
    assert_eq!(fault.ending(), "fault: FAULT at 0x00000000 (pc 0x00000010)");
    let stopped = Run {
        code: 103,
        ..Run::default()
    };
    assert_eq!(stopped.ending(), "exit 103");
    assert_eq!(Run::default().ending(), "waiting");
    let panicked = Run {
        code: 112,
        err: "app panicked: out of memory: 1024 bytes\n".into(),
        ..Run::default()
    };
    assert_eq!(
        panicked.panic(),
        Some("app panicked: out of memory: 1024 bytes")
    );
    assert_eq!(panicked.ending(), "exit 112");
    assert_eq!(fault.panic(), None);
    assert!(
        read_run(&["blur 0,0 1x1".to_string()])
            .unwrap_err()
            .starts_with("unreadable draw call")
    );
}

#[test]
fn a_text_shows_only_inside_the_clip_it_was_drawn_under() {
    use crate::testing::checks::tests::op;
    use crate::testing::trace::{Frame, Rect};

    let frame = Frame::new(vec![
        op("text 10,10 80x20 f0 left c4 m1 ink 10,10 80x20 | Above"),
        op("clip 0,100 480x200"),
        op("text 10,90 80x20 f0 left c4 m1 ink 10,90 80x20 | Cut"),
        op("text 10,400 80x20 f0 left c4 m1 ink 10,400 80x20 | Hidden"),
        op("clip 0,0 32767x32767"),
        op("text 10,500 80x20 f0 left c4 m1 ink 10,500 80x20 | Below"),
    ]);
    let shown: Vec<(&str, Rect)> = frame
        .shown_texts()
        .iter()
        .map(|text| (text.op.text.as_str(), text.words))
        .collect();
    assert_eq!(
        shown,
        vec![
            ("Above", Rect::new(10, 10, 80, 20)),
            ("Cut", Rect::new(10, 100, 80, 10)),
            ("Below", Rect::new(10, 500, 80, 20)),
        ]
    );
    assert_eq!(
        Rect::new(0, 0, 10, 10).within(&Rect::new(20, 20, 5, 5)),
        Rect::new(20, 20, 0, 0),
        "boxes that don't meet leave nothing"
    );
}

/// A frame the runner held off the panel (the Back that stopped a download
/// on its way) is not a frame: the next is what is drawn after it. Shown
/// after all (`# unheld`), it comes ahead of what is drawn since.
#[test]
fn a_held_frame_is_dropped_or_shown_ahead_of_what_follows() {
    let lines = [
        "fill 0,0 1x1 c4",
        "describe 0,0 1x1 bar | Stopped",
        "# held",
        "fill 0,0 2x2 c4",
        "refresh",
        "fill 0,0 3x3 c4",
        "# held",
        "fill 0,0 4x4 c4",
        "# unheld",
        "refresh",
    ]
    .map(String::from)
    .to_vec();
    let run = read_run(&lines).unwrap();
    let widths = |frame: usize| -> Vec<i32> {
        run.frames[frame]
            .ops
            .iter()
            .map(|drawn| drawn.rect.width)
            .collect()
    };
    assert_eq!(run.frames.len(), 2);
    assert_eq!(widths(0), [2]);
    assert!(run.frames[0].reports.is_empty(), "the held report goes too");
    assert_eq!(widths(1), [3, 4]);
}

/// Read a line at a time, the screen at each line is the last frame of the
/// whole run read up to it; an unreadable line stays the answer after it.
#[test]
fn a_trace_read_as_it_comes_shows_its_last_frame() {
    let lines = [
        "# line heights 18 34 43",
        "fill 0,0 1x1 c4",
        "refresh",
        "fill 0,0 2x2 c4",
        "# held",
        "fill 0,0 3x3 c4",
        "# unheld",
        "refresh",
        "fill 0,0 5x5 c4",
        "[exit 0]",
    ]
    .map(String::from)
    .to_vec();
    let mut reader = Reader::default();
    for (count, line) in lines.iter().enumerate() {
        reader.read(line);
        let whole = read_run(&lines[..=count]).unwrap();
        let screen = reader.screen().unwrap();
        let widths = |run: &Run| -> Vec<i32> {
            run.frames.last().map_or_else(Vec::new, |frame| {
                frame.ops.iter().map(|drawn| drawn.rect.width).collect()
            })
        };
        assert!(screen.frames.len() <= 1);
        assert_eq!(widths(&screen), widths(&whole));
        assert_eq!(screen.pending.len(), whole.pending.len());
        assert_eq!(
            (screen.line_heights, screen.notes.clone()),
            (whole.line_heights, whole.notes.clone())
        );
    }
    assert_eq!(reader.into_run().unwrap().frames.len(), 2);
    let mut broken = Reader::default();
    broken.read("blur 0,0 1x1");
    broken.read("refresh");
    assert_eq!(
        broken.screen().unwrap_err(),
        "unreadable draw call: blur 0,0 1x1"
    );
    assert!(broken.into_run().is_err());
}
