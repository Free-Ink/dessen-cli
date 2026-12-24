use crate::model::count::Count;

#[test]
fn starts_with_no_taps() {
    let count = Count::default();
    assert_eq!(count.number(), "0");
    assert_eq!(count.detail(), "No taps yet");
}

#[test]
fn each_tap_adds_one_and_its_words() {
    let mut count = Count::default();
    count.add();
    assert_eq!((count.number(), count.detail()), ("1", "1 tap"));
    count.add();
    assert_eq!((count.number(), count.detail()), ("2", "2 taps"));
    for _ in 0..10 {
        count.add();
    }
    assert_eq!((count.number(), count.detail()), ("12", "12 taps"));
}

#[test]
fn reset_starts_again() {
    let mut count = Count::default();
    count.add();
    count.add();
    count.reset();
    assert_eq!((count.number(), count.detail()), ("0", "No taps yet"));
}
