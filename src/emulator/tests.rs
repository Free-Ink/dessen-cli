use std::path::PathBuf;

use clap::ValueEnum;

use crate::emulator::desktop::{panics, steps};
use crate::emulator::{Board, Launch};

fn launch(window: bool, steps: &[&str]) -> Launch {
    Launch {
        firmware: PathBuf::from("firmware.bin"),
        board: Board::X3,
        card: None,
        home: Some("word-game".to_string()),
        window,
        turbo: false,
        wifi: false,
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
fn board_names_are_eink_qemus_and_crosspoints() {
    let emulated: Vec<&str> = Board::value_variants()
        .iter()
        .filter(|board| board.emulated())
        .map(|board| board.name())
        .collect();
    assert_eq!(emulated, ["x3", "x4", "x4pro", "picco"]);
    assert!(!Board::EegoA4.emulated() && !Board::Sticky.emulated());
    assert_eq!(Board::EegoA4.name(), "eego_a4");
    for board in Board::value_variants() {
        assert_eq!(Board::from_str(board.name(), false), Ok(*board));
    }
}

#[test]
fn a_panic_the_firmware_logged_is_said() {
    let log = "[1234] [INF] [DSN] Guest allocation headroom: free=146264\n\
               [61462] [ERR] [DSN] App panicked: out of memory: 8192 bytes (/plugins/panic/app.bin)\n";
    assert_eq!(
        panics(log),
        ["app panicked: out of memory: 8192 bytes (/plugins/panic/app.bin)"]
    );
    assert_eq!(
        panics("[1] [ERR] [DSN] App fault at 0x00000000 (pc 0x00000010)"),
        Vec::<String>::new()
    );
}
