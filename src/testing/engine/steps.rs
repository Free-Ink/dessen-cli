//! A walk run one step at a time, on a painted release image: what each step
//! used of the heap and stack, the instructions it ran, and the screen it
//! ended on. A release image reports nothing, so the walk runs first on the
//! test image, in a run of its own, for where its `@label` taps land and the
//! title each step's bar reports.

use std::path::Path;

use crate::runtime::options::Paint;
use crate::testing::checks::Size;
use crate::testing::engine::drive::{point_event, screen_run, tap_on_label};
use crate::testing::engine::files::{TempDir, join};
use crate::testing::engine::numbers::coordinate;
use crate::testing::fixtures::storage;
use crate::testing::peaks::screens::reported_title;
use crate::testing::player::{PlayConfig, Player, StepUse};
use crate::testing::spec::{Spec, Walk};
use crate::testing::trace::Run;

/// One step of a walk: the event as the scenario file writes it (`start`
/// for what the app does before the first one), what it used, the trace up
/// to its end with only its last frame (the screen it ended on), and the
/// title its bar reports on the test image (whole, where the release image
/// may draw it cut short).
pub struct Step {
    pub event: String,
    pub used: StepUse,
    pub run: Run,
    pub title: Option<String>,
}

/// The images a walk is measured with: `release` measured, and `labels`
/// (the test build, whose components report what they are) to find where
/// the walk's `@label` taps land and what each screen's bar is titled.
/// Without it, a walk cannot tap on words.
pub struct Images<'images> {
    pub release: &'images str,
    pub labels: Option<&'images str>,
}

/// What the run on the test image gave: each event's runner text, and the
/// title the bar reports at the start and after each event.
struct Labelled {
    texts: Vec<String>,
    titles: Vec<Option<String>>,
}

/// Runs `walk` at `size` on the release image, painted with `paint`, and
/// measures each step on its own. `root` is where the scenario's manifest
/// path starts.
pub fn walk_steps(
    root: &str,
    spec: &Spec,
    walk: &Walk,
    images: &Images,
    size: Size,
    paint: Paint,
) -> Result<Vec<Step>, String> {
    let mut config = PlayConfig {
        image: images.release.to_string(),
        width: size.0,
        height: size.1,
        board: walk.board.clone(),
        covers: walk.covers,
        manifest: (!spec.manifest.is_empty()).then(|| join(root, &spec.manifest)),
        ..PlayConfig::default()
    };
    let scratch = TempDir::new().map_err(|error| format!("a temporary folder: {error}"))?;
    let base = Path::new(&spec.path).parent().unwrap_or(Path::new("."));
    let labelled = if let Some(labels) = images.labels {
        let mut on_test = config.clone();
        on_test.image = labels.to_string();
        (on_test.fs_root, on_test.net_root) =
            storage(&walk.fs, &walk.net, base, &scratch.path().join("labels"))?;
        labelled(&on_test, &walk.events, size)?
    } else {
        Labelled {
            texts: walk
                .events
                .iter()
                .map(|event| runner_text(None, event, size))
                .collect::<Result<_, _>>()?,
            titles: Vec::new(),
        }
    };
    let mut titles = labelled.titles.into_iter();
    config.paint = Some(paint);
    (config.fs_root, config.net_root) =
        storage(&walk.fs, &walk.net, base, &scratch.path().join("steps"))?;
    let mut player = Player::start(&config)?;
    let mut steps = vec![measured(&mut player, "start", titles.next().flatten())?];
    for (event, text) in walk.events.iter().zip(labelled.texts) {
        player.events(&text);
        steps.push(measured(&mut player, event, titles.next().flatten())?);
    }
    Ok(steps)
}

/// A run of `config`'s image (the test build): each event's runner text,
/// its labels found on the screen shown then, and the title the bar
/// reports at the start and after each event.
fn labelled(config: &PlayConfig, events: &[String], size: Size) -> Result<Labelled, String> {
    let mut player = Player::start(config)?;
    let title = |player: &Player| -> Result<Option<String>, String> {
        Ok(reported_title(&screen_run(player)?))
    };
    let mut texts = Vec::new();
    let mut titles = vec![title(&player)?];
    for event in events {
        let text = runner_text(Some(&player), event, size)?;
        player.events(&text);
        texts.push(text);
        titles.push(title(&player)?);
    }
    Ok(Labelled { texts, titles })
}

/// What the player used since the last step, and its trace so far.
fn measured(player: &mut Player, event: &str, title: Option<String>) -> Result<Step, String> {
    let used = player.step_use().ok_or_else(|| {
        let why = if player.err.is_empty() {
            "the app did not start".to_string()
        } else {
            player.err.trim_end().to_string()
        };
        format!("{event}: nothing measured: {why}")
    })?;
    Ok(Step {
        event: event.to_string(),
        used,
        run: screen_run(player)?,
        title,
    })
}

/// The runner's text for one event of a scenario file, as `drive` sends it:
/// a label is found on what the player shows now.
fn runner_text(player: Option<&Player>, event: &str, size: Size) -> Result<String, String> {
    if let Some(label) = event.strip_prefix('@') {
        let player = player.ok_or_else(|| {
            format!("{event}: a tap on words needs the test image (dsn build --test)")
        })?;
        return tap_on_label(player, event, label, size);
    }
    if (event.starts_with('t') || event.starts_with('T')) && event.contains(',') {
        let (horizontal, vertical) = event[1..].split_once(',').unwrap_or_default();
        let kind = event.chars().next().unwrap_or('t');
        return Ok(point_event(
            kind,
            coordinate(horizontal, size.0),
            coordinate(vertical, size.1),
        ));
    }
    if let Some(typed) = event.strip_prefix("type:") {
        return Ok(format!("{typed}\n"));
    }
    Ok(event.to_string())
}
