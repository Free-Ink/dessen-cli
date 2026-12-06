use fatfs::TimeProvider;

use crate::emulator::card::clock::FixedClock;

#[test]
fn stops_at_the_start_of_1980() {
    let now = FixedClock.get_current_date_time();
    assert_eq!((now.date.year, now.date.month, now.date.day), (1980, 1, 1));
    assert_eq!((now.time.hour, now.time.min, now.time.sec), (0, 0, 0));
}
