//! Running a check: finding what it names, then asking the relation.

use crate::testing::intent::relations::{RELATIONS, boxed};
use crate::testing::intent::{Ask, IntentCheck, Subject, Thing};
use crate::testing::text::repr::repr;

// ---- running one --------------------------------------------------------------

/// The things a subject names: by kind and label; without a kind, reports
/// first, then buttons, then texts, reported or drawn (a button's text is
/// inside the button, a toggle's label inside the toggle).
pub(super) fn matches(subject: &Subject, all: &[Thing]) -> Vec<usize> {
    let tier_of = |thing: &Thing| {
        if thing.kind == "text" {
            2
        } else if thing.reported {
            0
        } else if thing.kind == "button" {
            1
        } else {
            2
        }
    };
    let mut found = Vec::new();
    for tier in 0..3 {
        if !found.is_empty() {
            break;
        }
        for (index, thing) in all.iter().enumerate() {
            if subject
                .label
                .as_ref()
                .is_some_and(|label| *label != thing.label)
            {
                continue;
            }
            if if subject.kind.is_empty() {
                tier_of(thing) != tier
            } else {
                thing.kind != subject.kind
            } {
                continue;
            }
            found.push(index);
        }
    }
    if subject.rank > 0 {
        found.retain(|&index| {
            all[index].rank == subject.rank || (all[index].rank == 0 && subject.rank == 1)
        });
    }
    found
}

pub(super) fn keys_of(thing: &Thing) -> String {
    if thing.props.is_empty() {
        return format!("this {} has no properties", thing.kind);
    }
    let keys: Vec<&str> = thing.props.iter().map(|prop| prop.0.as_str()).collect();
    format!("this {} has {}", thing.kind, keys.join(", "))
}

/// One thing, or why not.
pub(super) fn one(subject: &Subject, all: &[Thing]) -> Result<usize, String> {
    let found = matches(subject, all);
    match found.len() {
        1 => Ok(found[0]),
        0 => {
            let mut shown: Vec<String> = Vec::new();
            for thing in all {
                let name = format!("{} {}", thing.kind, repr(&thing.label));
                if !shown.contains(&name) {
                    shown.push(name);
                }
            }
            shown.sort();
            let mut list = shown
                .iter()
                .take(12)
                .cloned()
                .collect::<Vec<_>>()
                .join(", ");
            if shown.len() > 12 {
                list.push_str(", ...");
            }
            Err(format!(
                "{} is not on the screen (it shows {list})",
                subject.text()
            ))
        }
        count => Err(format!(
            "{} is {count} things on the screen: add #1 to #{count}{}",
            subject.text(),
            if subject.kind.is_empty() {
                ", or a kind"
            } else {
                ""
            }
        )),
    }
}

/// Runs one check on a frame's things: `Ok` when it holds, else what is
/// wrong. The things it named are added to `named` (indices into `all`).
pub fn run_check(check: &IntentCheck, all: &[Thing], named: &mut Vec<usize>) -> Result<(), String> {
    if let Ask::Shown = check.ask {
        let found = matches(&check.subject, all);
        named.extend(&found);
        if !check.negated && found.is_empty() {
            return one(&check.subject, all).map(|_| ());
        }
        if check.negated && !found.is_empty() {
            return Err(format!(
                "{} is on the screen, at {}",
                check.subject.text(),
                boxed(&all[found[0]].rect)
            ));
        }
        return Ok(());
    }
    let subject = one(&check.subject, all)?;
    named.push(subject);
    match &check.ask {
        Ask::Props(props) => {
            for (key, want) in props {
                let have = all[subject].props.iter().find(|prop| prop.0 == *key);
                let holds = have.is_some_and(|prop| prop.1 == *want);
                if holds == check.negated {
                    let Some(have) = have else {
                        return Err(format!(
                            "{} has no {key} ({})",
                            check.subject.text(),
                            keys_of(&all[subject])
                        ));
                    };
                    return Err(format!(
                        "{} is {}{key}={want}: it is {key}={}",
                        check.subject.text(),
                        if check.negated { "" } else { "not " },
                        have.1
                    ));
                }
            }
            Ok(())
        }
        Ask::Where(relation, object) => {
            let relation = &RELATIONS[*relation];
            let other = one(object, all)?;
            named.push(other);
            if (relation.holds)(&all[subject].rect, &all[other].rect) == check.negated {
                return Err(format!(
                    "{} is {}{} {}: {}",
                    check.subject.text(),
                    if check.negated { "" } else { "not " },
                    relation.words,
                    object.text(),
                    (relation.why)(&all[subject].rect, &all[other].rect)
                ));
            }
            Ok(())
        }
        Ask::Shown => unreachable!(),
    }
}
