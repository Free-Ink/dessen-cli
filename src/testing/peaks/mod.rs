//! `dsn test --peaks`: every walk run on the release image one step at a
//! time, with the heap and stack painted again after each step, so each
//! step's heap, stack and instructions are its own. Steps are grouped by the
//! screen they end on, named by its bar's title.

mod cache;
mod progress;
pub mod screens;
pub mod text;

use std::path::Path;

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};

use crate::project::Project;
use crate::report::footprint::Footprint;
use crate::report::peaks::{heap_room, paint};
use crate::runtime::options::Paint;
use crate::testing::engine::steps::{Images, Step, walk_steps};
use crate::testing::peaks::progress::Progress;
use crate::testing::peaks::screens::screen_title;
use crate::testing::spec::lines::parse_size;
use crate::testing::spec::{Spec, Walk, read_spec};
use crate::testing::workers::{self, Job, in_order};

/// What every walk used, step by step, per screen, and at most.
#[derive(Serialize, Deserialize, Default)]
pub struct Peaks {
    /// The bytes the heap can hand out; `None` without `dessen::heap!`.
    pub heap_room: Option<u32>,
    /// The stack's room: from the end of `.bss` to the top.
    pub stack_room: u32,
    pub walks: Vec<WalkPeaks>,
    pub screens: Vec<ScreenPeak>,
    pub most: Most,
}

/// One walk at one size.
#[derive(Serialize, Deserialize, Clone)]
pub struct WalkPeaks {
    pub app: String,
    pub walk: String,
    pub size: String,
    pub steps: Vec<StepPeak>,
    /// False when the heap's free list could not be read: each step's heap
    /// then counts what the steps before it wrote too.
    pub heap_alone: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct StepPeak {
    pub event: String,
    pub screen: String,
    pub heap: u32,
    pub stack: u32,
    pub instructions: u64,
}

/// The most any one step used that ended on a screen.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ScreenPeak {
    pub screen: String,
    pub heap: u32,
    pub stack: u32,
    pub instructions: u64,
    pub steps: usize,
}

/// The most any step used, and where: `app/walk@size`, the step's event.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq, Eq)]
pub struct Most {
    pub heap: u32,
    pub heap_at: String,
    pub stack: u32,
    pub stack_at: String,
    pub instructions: u64,
    pub instructions_at: String,
}

/// Which walks and sizes to measure: `None` and empty for all.
#[derive(Default, Serialize)]
pub struct Selection {
    pub walk: Option<String>,
    pub sizes: Vec<String>,
}

/// Runs every walk of the app's scenario files on the release `image`
/// (whose ELF `footprint` was read from), one step at a time; `labels` is
/// the test image, which finds where `@label` taps land and names each
/// screen by the title its bar reports. Without it, screens are named by
/// the titles they draw, and a walk cannot tap on words. The walks run
/// side by side, one per core; the peaks are kept in `build/peaks/` and
/// taken again while nothing they come from changed.
pub fn measure(
    project: &Project,
    image: &Path,
    labels: Option<&Path>,
    footprint: &Footprint,
    selection: &Selection,
) -> Result<Peaks> {
    let files = project.scenario_files()?;
    if files.is_empty() {
        bail!(
            "no walks to measure: {} has none (dsn new makes one)",
            project.show(&project.tests)
        );
    }
    let root = project.root.to_string_lossy();
    let release = image.to_string_lossy();
    let labels_path = labels;
    let labels = labels.map(Path::to_string_lossy);
    let images = Images {
        release: &release,
        labels: labels.as_deref(),
    };
    let painted = paint(footprint);
    let specs = files
        .iter()
        .map(|file| read_spec(&file.to_string_lossy()).map_err(anyhow::Error::msg))
        .collect::<Result<Vec<_>>>()?;
    let mut runs = Vec::new();
    for spec in &specs {
        for (index, walk) in spec.walks.iter().enumerate() {
            if selection
                .walk
                .as_ref()
                .is_some_and(|wanted| *wanted != walk.name)
            {
                continue;
            }
            for size in &walk.sizes {
                if selection.sizes.is_empty() || selection.sizes.contains(size) {
                    runs.push((spec, index, walk, size));
                }
            }
        }
    }
    if runs.is_empty() {
        bail!("no walk is left to measure: see --walk and --sizes");
    }
    let kept = {
        let inputs = cache::Inputs {
            root: &project.root,
            image,
            labels: labels_path,
            paint: painted,
            heap_room: heap_room(footprint),
            stack_room: footprint.stack,
            selection,
            specs: &specs,
        };
        cache::Kept::new(project, image, &inputs)?
    };
    if let Some(peaks) = kept.read() {
        return Ok(peaks);
    }
    let jobs: Vec<Job> = runs
        .iter()
        .map(|(spec, index, _, size)| Job::Steps {
            root: root.to_string(),
            spec: spec.path.clone(),
            walk: *index,
            release: release.to_string(),
            labels: labels.as_deref().map(String::from),
            size: (*size).clone(),
            paint: painted,
        })
        .collect();
    let label = |done: usize| {
        let (spec, _, walk, size) = runs[done];
        format!("{}/{}@{size}", spec.app, walk.name)
    };
    let mut progress = Progress::start(runs.len());
    progress.show(0, &label(0));
    let here = |done: usize| {
        let (spec, _, walk, size) = runs[done];
        walk_peaks_of(&root, spec, walk, &images, size, painted)
    };
    let mut walks = Vec::new();
    in_order(&jobs, workers::cores(), here, |done, measured| {
        walks.push(measured.map_err(|problem| anyhow::anyhow!("{}: {problem}", label(done)))?);
        if done + 1 < runs.len() {
            progress.show(done + 1, &label(done + 1));
        }
        Ok::<(), anyhow::Error>(())
    })?;
    progress.finish();
    let peaks = summarize(heap_room(footprint), footprint.stack, walks);
    kept.write(&peaks);
    Ok(peaks)
}

/// One walk at `size`, measured a step at a time: its steps' peaks.
fn walk_peaks_of(
    root: &str,
    spec: &Spec,
    walk: &Walk,
    images: &Images,
    size: &str,
    paint: Paint,
) -> Result<WalkPeaks, String> {
    let dimensions = parse_size(size).unwrap_or((0, 0));
    let steps = walk_steps(root, spec, walk, images, dimensions, paint)?;
    Ok(walk_peaks(&spec.app, &walk.name, size, &steps))
}

/// A worker's walk: the walk at `walk` in the scenario file at `spec`,
/// measured at `size`, as [`measure`] measures each.
pub fn stepped(
    root: &str,
    spec: &str,
    walk: usize,
    release: &str,
    labels: Option<&str>,
    size: &str,
    paint: Paint,
) -> Result<WalkPeaks, String> {
    let spec = read_spec(spec)?;
    let walk = spec
        .walks
        .get(walk)
        .ok_or_else(|| format!("{}: no walk {walk}", spec.path))?;
    let images = Images { release, labels };
    walk_peaks_of(root, &spec, walk, &images, size, paint)
}

/// One walk's steps, each named by the screen it ends on: the title its bar
/// reports on the test image, else the one it draws (cut short where the
/// screen is narrow), else the screen before it (a step that refreshed
/// nothing).
pub fn walk_peaks(app: &str, walk: &str, size: &str, steps: &[Step]) -> WalkPeaks {
    let mut screen = String::from("(nothing drawn)");
    let mut peaks = Vec::new();
    for step in steps {
        if let Some(title) = step.title.clone().or_else(|| screen_title(&step.run)) {
            screen = title;
        }
        peaks.push(StepPeak {
            event: step.event.clone(),
            screen: screen.clone(),
            heap: step.used.heap,
            stack: step.used.stack,
            instructions: step.used.instructions,
        });
    }
    WalkPeaks {
        app: app.to_string(),
        walk: walk.to_string(),
        size: size.to_string(),
        steps: peaks,
        heap_alone: steps.iter().all(|step| step.used.heap_alone),
    }
}

/// The screens, in the order first reached, and the most of each.
pub fn summarize(heap_room: Option<u32>, stack_room: u32, walks: Vec<WalkPeaks>) -> Peaks {
    let mut screens: Vec<ScreenPeak> = Vec::new();
    let mut most = Most::default();
    for walk in &walks {
        let label = format!("{}/{}@{}", walk.app, walk.walk, walk.size);
        for step in &walk.steps {
            let at = || format!("{label} {}", step.event);
            if step.heap > most.heap {
                (most.heap, most.heap_at) = (step.heap, at());
            }
            if step.stack > most.stack {
                (most.stack, most.stack_at) = (step.stack, at());
            }
            if step.instructions > most.instructions {
                (most.instructions, most.instructions_at) = (step.instructions, at());
            }
            match screens.iter_mut().find(|known| known.screen == step.screen) {
                Some(known) => {
                    known.heap = known.heap.max(step.heap);
                    known.stack = known.stack.max(step.stack);
                    known.instructions = known.instructions.max(step.instructions);
                    known.steps += 1;
                }
                None => screens.push(ScreenPeak {
                    screen: step.screen.clone(),
                    heap: step.heap,
                    stack: step.stack,
                    instructions: step.instructions,
                    steps: 1,
                }),
            }
        }
    }
    Peaks {
        heap_room,
        stack_room,
        walks,
        screens,
        most,
    }
}

#[cfg(test)]
mod tests;
