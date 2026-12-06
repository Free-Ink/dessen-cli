use crate::report::boards::{APP_MEMORY, BOARDS};
use crate::report::footprint::{Footprint, last_segment};

#[test]
fn finds_the_heap_by_its_name() {
    assert_eq!(last_segment("_ZN5tally4HEAP17h0123456789abcdefE"), "HEAP");
    assert_eq!(last_segment("HEAP"), "HEAP");
    assert_eq!(last_segment("_ZN5tally4main17h0123456789abcdefE"), "main");
}

#[test]
fn a_board_fits_what_it_can_give() {
    let footprint = Footprint {
        app: "tally".into(),
        image: 30_000,
        manifest: 80,
        api_version: 1,
        memory: 200 * 1024,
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
    assert!(footprint.fits(&BOARDS[1], false));
    let small = Footprint {
        memory: APP_MEMORY,
        ..footprint
    };
    assert!(small.fits(&BOARDS[0], false));
    assert!(!small.fits(&BOARDS[0], true), "psram needs a PSRAM board");
}
