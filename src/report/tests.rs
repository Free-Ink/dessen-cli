use crate::report::boards::{APP_MEMORY, CEILING, boards, ceiling};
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
        compressed: true,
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
    assert!(!footprint.fits(&boards()[0], false));
    assert!(
        !footprint.fits(&boards()[1], false),
        "a PSRAM board holds it to the ceiling too"
    );
    let shown = footprint.text(false, false);
    assert!(
        shown.contains("    FAIL Xteink X3, Xteink X4 (ESP32-C3, no PSRAM) over the ceiling\n"),
        "{shown}"
    );
    let small = Footprint {
        memory: CEILING,
        ..footprint
    };
    assert!(small.fits(&boards()[0], false));
    assert!(small.fits(&boards()[1], false));
    assert!(!small.fits(&boards()[0], true), "psram needs a PSRAM board");
    assert_eq!(APP_MEMORY - CEILING, 4 * 1024, "a buffer is kept free");
}

/// An app that requires psram is held to what a PSRAM board gives an app,
/// not to the ceiling, and a board without PSRAM says it is unsupported.
#[test]
fn an_app_that_requires_psram_is_held_to_the_psram_boards() {
    assert_eq!(ceiling(false), CEILING);
    assert_eq!(ceiling(true), 4 * 1024 * 1024);
    let footprint = Footprint {
        app: "opds-browser".into(),
        image: 104_852,
        manifest: 94,
        api_version: 1,
        compressed: true,
        memory: 118_992,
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
    assert!(footprint.fits(&boards()[1], true));
    assert!(!footprint.fits(&boards()[0], true));
    assert!(
        !footprint.fits(&boards()[1], false),
        "without psram, the ceiling"
    );
    let shown = footprint.text(true, false);
    assert!(
        shown.contains("asked for: 116.2 KB of the 4,194,304 B a PSRAM board gives an app\n")
            && shown.contains(
                "    FAIL Xteink X3, Xteink X4 (ESP32-C3, no PSRAM) unsupported: the app requires psram\n"
            )
            && shown.contains(
                "    ok   BOOX Picco, EEGO Reader A4, M5Stack Paper Mono, Metalio E-Ink 4, \
                 Seeed Sticky, Waveshare ESP32-S3-ePaper-3.97, Xteink X4 Classic, Xteink X4 Pro \
                 (ESP32-S3, PSRAM)\n"
            ),
        "{shown}"
    );
}
