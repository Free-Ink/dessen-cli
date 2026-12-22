//! A walk's last screen against its golden: the picture and the elements.

use std::path::Path;

use crate::testing::checks::elements::{compare_elements, elements_text, read_elements};
use crate::testing::engine::files::{join, write_file};
use crate::testing::engine::live::Outcome;
use crate::testing::engine::options::Options;
use crate::testing::engine::trace_text::cut;
use crate::testing::goldens::{Drawn, Goldens, Shared, size_suffix};
use crate::testing::pictures::{compare, decode_gray1, diff_picture};
use crate::testing::spec::{Spec, Walk};
use crate::testing::text::diff::unified_diff;
use crate::testing::text::split::split_lines;
use crate::testing::trace::{Frame, Run};

pub(super) const DIFF_LINES: usize = 30;

/// The app as `make xpui-bless APP=` names it: nook for `nook_xpui`.
pub(super) fn app_name(app: &str) -> &str {
    app.strip_suffix("_xpui")
        .filter(|name| !name.is_empty())
        .unwrap_or(app)
}

/// What differs from a golden, and what moved within the tolerance.
#[derive(Default)]
pub(super) struct Differences {
    pub(super) differs: Vec<String>,
    pub(super) notes: Vec<String>,
}

/// The picture drawn now against the golden's in `goldens`: a diff picture
/// under build/ when ink moved more than the tolerance.
pub(super) fn compare_pictures(
    options: &Options,
    spec: &Spec,
    walk: &Walk,
    goldens: &Goldens,
    old: &Drawn,
    now: &Drawn,
    screen: &str,
) -> Differences {
    let tolerance = options.tolerance;
    let mut found = Differences::default();
    let (before, after) = match (decode_gray1(&old.png), decode_gray1(&now.png)) {
        (Err(error), _) | (_, Err(error)) => {
            found
                .differs
                .push(format!("the picture cannot be read: {error}"));
            return found;
        }
        (Ok(before), Ok(after)) => (before, after),
    };
    let mismatch = compare(&before, &after, tolerance);
    match mismatch.count {
        None => found.differs.push("the picture changed size".into()),
        Some(0) => found.notes.push(format!(
            "the picture moved within {tolerance} px: {screen}.png"
        )),
        Some(count) => {
            let diff = format!(
                "build/screen-diffs/{}/{}{}.png",
                spec.app,
                walk.name,
                size_suffix(goldens.size())
            );
            write_file(
                &join(&options.root, &diff),
                &diff_picture(&before, &after, &mismatch.bad),
            );
            let stamp = format!("dessen {}", options.version);
            let drawn_by = &goldens.drawn_by;
            if !drawn_by.is_empty() && *drawn_by != stamp {
                found.differs.push(format!(
                    "the golden was drawn by {drawn_by} and this is {stamp}: a renderer change, not a broken screen? \
                     Look at {diff}; if only the drawing changed, bless it (make xpui-bless APP={})",
                    app_name(&spec.app)
                ));
            } else {
                let bounds = mismatch.bounds;
                found.differs.push(format!(
                    "{count} pixels of ink moved more than {tolerance} px, within {},{} {}x{}; see {diff}",
                    bounds.left, bounds.top, bounds.width, bounds.height
                ));
            }
        }
    }
    found
}

/// The elements drawn now against the golden's, after the picture's
/// differences (`found`): what moved, and the diff when anything differs.
pub(super) fn compare_element_lists(
    options: &Options,
    old: &Drawn,
    now: &Drawn,
    screen: &str,
    found: &mut Differences,
) {
    let tolerance = options.tolerance;
    let moved = compare_elements(
        &read_elements(&old.elements),
        &read_elements(&now.elements),
        tolerance,
    );
    let indent = "\n          ";
    if !moved.is_empty() {
        found.differs.push(format!(
            "elements changed:{indent}{}",
            cut(moved.clone()).join(indent)
        ));
    }
    if moved.is_empty() && found.differs.is_empty() {
        found.notes.push(format!(
            "the elements moved within {tolerance} px: {screen}.elements"
        ));
    }
    if !found.differs.is_empty() && !options.update {
        let diff = unified_diff(
            &split_lines(&old.elements),
            &split_lines(&now.elements),
            "golden",
            "now",
        );
        found.differs.push(format!(
            "the elements (diff):{indent}{}",
            cut(diff).join(indent)
        ));
    }
}

/// The last screen at a golden size against its golden in `goldens`, that
/// size's: recorded when it has none, else compared (or updated, with --update).
pub(super) fn compare_with_golden(
    options: &Options,
    spec: &Spec,
    walk: &Walk,
    result: &Run,
    last: &Frame,
    goldens: &mut Goldens,
    outcome: &mut Outcome,
) {
    let drawn = Drawn {
        png: result.png.clone(),
        elements: elements_text(last),
        ending: result.ending(),
    };
    goldens.record(&walk.name, drawn.clone());
    let folder = shown(goldens.dir());
    let Some(old) = goldens.screen(&walk.name) else {
        match goldens.shared(&walk.name, &drawn) {
            Some(Shared::Recorded(same)) => outcome.notes.push(format!(
                "recorded: it ends on {same}, a screen already in {folder}"
            )),
            Some(Shared::ThisRun(same)) => outcome.notes.push(format!(
                "recorded: it ends on {same}, the screen walk {same} drew"
            )),
            None => outcome.problems.push(format!(
                "new golden written, look at it and run again: {}",
                shown(&goldens.file(&walk.name, "png"))
            )),
        }
        return;
    };
    let screen = format!(
        "{folder}/{}{}",
        goldens
            .find(&walk.name)
            .map_or("", |entry| entry.screen.as_str()),
        size_suffix(goldens.size())
    );

    let mut found = if old.png == drawn.png {
        Differences::default()
    } else {
        compare_pictures(options, spec, walk, goldens, &old, &drawn, &screen)
    };
    if old.elements != drawn.elements {
        compare_element_lists(options, &old, &drawn, &screen, &mut found);
    }
    if old.ending != drawn.ending {
        found.differs.push(format!(
            "it ends differently: {}, was {}",
            drawn.ending, old.ending
        ));
    }

    outcome.notes.append(&mut found.notes);
    if options.update && old != drawn {
        outcome.notes.push(format!("golden updated: {screen}"));
    } else if !found.differs.is_empty() {
        outcome.problems.push(format!(
            "differs from {screen}:\n        - {}",
            found.differs.join("\n        - ")
        ));
    }
}

/// A folder as messages show it: from the current folder when it is under it.
fn shown(folder: &Path) -> String {
    let here = std::env::current_dir().unwrap_or_default();
    folder
        .strip_prefix(&here)
        .unwrap_or(folder)
        .display()
        .to_string()
}
