use crate::runtime::session::pixels;
use crate::runtime::version;

#[test]
fn the_version_is_the_one_dsn_names() {
    assert_eq!(version(), env!("DESSEN_VERSION"));
    assert_eq!(version().split('.').count(), 3, "{}", version());
}

#[test]
fn sizes_must_fit_the_runner() {
    assert_eq!(pixels(480, 800), Ok((480, 800)));
    assert!(pixels(0, 800).is_err());
    assert!(pixels(40_000, 800).is_err());
}
