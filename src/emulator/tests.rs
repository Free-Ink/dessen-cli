use std::path::PathBuf;

use clap::ValueEnum;

use crate::emulator::desktop::steps;
use crate::emulator::{Board, Launch};

fn launch(window: bool, steps: &[&str]) -> Launch {
    Launch {
        firmware: PathBuf::from("firmware.bin"),
        board: Board::X3,
        card: None,
        open_app: true,
        window,
        turbo: false,
        steps: steps.iter().map(ToString::to_string).collect(),
    }
}

#[test]
fn waits_for_the_boot_unless_given_steps() {
    assert_eq!(steps(&launch(true, &[])), ["ready"]);
    assert_eq!(steps(&launch(false, &[])), ["ready", "shot:app"]);
    assert_eq!(
        steps(&launch(false, &["ready", "press:confirm"])),
        ["ready", "press:confirm"]
    );
}

#[test]
fn board_names_are_eink_qemus() {
    let names: Vec<&str> = Board::value_variants()
        .iter()
        .map(|board| board.name())
        .collect();
    assert_eq!(names, ["x3", "x4", "x4pro", "picco"]);
    for board in Board::value_variants() {
        assert_eq!(Board::from_str(board.name(), false), Ok(*board));
    }
}
