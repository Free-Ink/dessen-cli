use crate::testing::fixtures::readstats_log;

#[test]
fn the_log_has_its_sessions_and_its_traps() {
    let log = readstats_log(1_764_000_000);
    let lines: Vec<&str> = log.split('\n').collect();
    assert_eq!(lines.len(), 36);
    assert!(lines[0].contains("\"start\":1760630400"));
    assert_eq!(lines[30], "not json");
    assert_eq!(lines[31].len(), 3000);
    assert!(lines[32].contains(r#""title":"The \"Left\" Hand""#));
    assert!(!log.ends_with('\n'));
}
