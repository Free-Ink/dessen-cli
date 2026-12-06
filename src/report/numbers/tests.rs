use crate::report::numbers::{bytes, grouped, kilobytes, share};

#[test]
fn groups_thousands() {
    assert_eq!(bytes(0), "0 B");
    assert_eq!(bytes(999), "999 B");
    assert_eq!(bytes(65_536), "65,536 B");
    assert_eq!(grouped(4_194_304), "4,194,304");
}

#[test]
fn kilobytes_and_megabytes() {
    assert_eq!(kilobytes(65_536), "64 KB");
    assert_eq!(kilobytes(65_200), "63.6 KB");
    assert_eq!(kilobytes(4 * 1024 * 1024), "4 MB");
    assert_eq!(kilobytes(1536 * 1024), "1.5 MB");
}

#[test]
fn shares() {
    assert_eq!(share(16_384, 65_536), "25.0 %");
    assert_eq!(share(1, 3), "33.3 %");
    assert_eq!(share(5, 0), "-");
}
