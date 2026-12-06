use std::io::{Cursor, Read, Seek, SeekFrom, Write};

use crate::emulator::card::window::PartitionWindow;

fn disk() -> Cursor<Vec<u8>> {
    Cursor::new((0..32).collect())
}

#[test]
fn reads_only_inside_the_window() {
    let mut window = PartitionWindow::new(disk(), 8, 4);
    let mut bytes = Vec::new();
    window.read_to_end(&mut bytes).expect("reads");
    assert_eq!(bytes, [8, 9, 10, 11]);
}

#[test]
fn writes_at_the_window_offset() {
    let mut window = PartitionWindow::new(disk(), 8, 4);
    window.seek(SeekFrom::Start(1)).expect("seeks");
    window.write_all(&[100, 101]).expect("writes");
    assert!(window.write_all(&[102, 103, 104]).is_err());
    let PartitionWindow { storage, .. } = window;
    assert_eq!(storage.into_inner()[8..12], [8, 100, 101, 102]);
}

#[test]
fn seeks_from_the_end_of_the_window() {
    let mut window = PartitionWindow::new(disk(), 8, 4);
    assert_eq!(window.seek(SeekFrom::End(0)).expect("seeks"), 4);
    assert_eq!(window.seek(SeekFrom::Current(-3)).expect("seeks"), 1);
    assert!(window.seek(SeekFrom::Current(-2)).is_err());
}
