//! Which of two versions is newer, as semantic versioning orders them:
//! numbers first; a pre-release (1.0.0-beta.2) comes before its release.

use std::cmp::Ordering;

/// Whether `candidate` is newer than `current`. A version that does not
/// parse is never newer.
pub fn is_newer(candidate: &str, current: &str) -> bool {
    match (parse(candidate), parse(current)) {
        (Some(candidate), Some(current)) => compare(&candidate, &current) == Ordering::Greater,
        _ => false,
    }
}

struct Version<'text> {
    numbers: [u64; 3],
    pre_release: Option<&'text str>,
}

fn parse(text: &str) -> Option<Version<'_>> {
    let text = text.trim().trim_start_matches('v');
    let text = text.split('+').next()?;
    let (release, pre_release) = match text.split_once('-') {
        Some((release, pre_release)) => (release, Some(pre_release)),
        None => (text, None),
    };
    let mut numbers = [0; 3];
    let mut parts = release.split('.');
    for number in &mut numbers {
        *number = parts.next()?.parse().ok()?;
    }
    parts.next().is_none().then_some(Version {
        numbers,
        pre_release,
    })
}

fn compare(left: &Version, right: &Version) -> Ordering {
    left.numbers
        .cmp(&right.numbers)
        .then_with(|| match (left.pre_release, right.pre_release) {
            (None, None) => Ordering::Equal,
            (None, Some(_)) => Ordering::Greater,
            (Some(_), None) => Ordering::Less,
            (Some(left), Some(right)) => compare_pre_releases(left, right),
        })
}

/// Part by part: numbers as numbers, below words; more parts is later.
fn compare_pre_releases(left: &str, right: &str) -> Ordering {
    let mut left_parts = left.split('.');
    let mut right_parts = right.split('.');
    loop {
        match (left_parts.next(), right_parts.next()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(left), Some(right)) => {
                let order = match (left.parse::<u64>(), right.parse::<u64>()) {
                    (Ok(left), Ok(right)) => left.cmp(&right),
                    (Ok(_), Err(_)) => Ordering::Less,
                    (Err(_), Ok(_)) => Ordering::Greater,
                    (Err(_), Err(_)) => left.cmp(right),
                };
                if order != Ordering::Equal {
                    return order;
                }
            }
        }
    }
}
