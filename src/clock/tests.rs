use crate::clock::stamp_at;

#[test]
fn stamps() {
    assert_eq!(stamp_at(0), "19700101-000000");
    // The screen tests' fixed clock: 2025-11-24 16:00:00 UTC.
    assert_eq!(stamp_at(1_764_000_000), "20251124-160000");
    assert_eq!(stamp_at(951_782_400), "20000229-000000");
}
