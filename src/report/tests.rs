use crate::report::boards::{APP_MEMORY, BOARDS, CEILING};
use crate::report::footprint::{Footprint, last_segment};

#[test]
fn finds_the_heap_by_its_name() {
    assert_eq!(last_segment("_ZN5tally4HEAP17h0123456789abcdefE"), "HEAP");
    assert_eq!(last_segment("HEAP"), "HEAP");
    assert_eq!(last_segment("_ZN5tally4main17h0123456789abcdefE"), "main");
}

#[test]
fn every_board_holds_an_app_to_the_ceiling() {
    let footprint = Footprint {
        app: "tally".into(),
        image: 30_000,
        manifest: 80,
        api_version: 1,
        memory: CEILING + 16,
        code: 0,
        constants: 0,
        data: 0,
        zeroed: 0,
        heap: None,
        stack: 0,
        end_of_zeroed: 0,
        stack_asked: None,
        largest: Vec::new(),
    };
    assert!(!footprint.fits(&BOARDS[0], false));
    assert!(
        !footprint.fits(&BOARDS[1], false),
        "a PSRAM board holds it to the ceiling too"
    );
    let shown = footprint.text(false, false);
    assert!(
        shown.contains("    FAIL X3, X4 (ESP32-C3, no PSRAM)   over the ceiling\n"),
        "{shown}"
    );
    let small = Footprint {
        memory: CEILING,
        ..footprint
    };
    assert!(small.fits(&BOARDS[0], false));
    assert!(small.fits(&BOARDS[1], false));
    assert!(!small.fits(&BOARDS[0], true), "psram needs a PSRAM board");
    let shown = small.text(true, false);
    assert!(
        shown.contains("    ok   X4 Pro, Picco (PSRAM)\n") && shown.contains("needs PSRAM\n"),
        "{shown}"
    );
    assert_eq!(APP_MEMORY - CEILING, 4 * 1024, "a buffer is kept free");
}
