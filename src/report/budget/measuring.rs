//! What the release build measures for its budget: the memory it asks for,
//! its code, and its walks' peaks.

use anyhow::Result;

use crate::project::Project;
use crate::report::budget::{Measured, too_much};
use crate::report::footprint::Footprint;
use crate::report::peaks::heap_room;
use crate::testing::peaks::{Peaks, Selection, measure};

/// The release build's numbers, with its walks run one step at a time
/// (`dsn test --peaks`) when it has any; needs `dsn build --test` first.
pub fn measured(project: &Project) -> Result<(Measured, Option<Peaks>)> {
    let image = project.release_image();
    let footprint = Footprint::of_build(project, &project.release_elf(), &image, 0)?;
    let peaks = if project.scenario_files()?.is_empty() {
        None
    } else {
        let test_image = project.test_image();
        let labels = test_image.is_file().then_some(test_image.as_path());
        Some(measure(
            project,
            &image,
            labels,
            &footprint,
            &Selection::default(),
        )?)
    };
    let mut measured = Measured {
        asks: footprint.memory,
        code: footprint.code,
        heap_peak: peaks.as_ref().map(|peaks| peaks.most.heap),
        stack_peak: peaks.as_ref().map(|peaks| peaks.most.stack),
        heap_room: heap_room(&footprint),
        stack_room: footprint.stack,
        test_heap_peak: None,
        test_stack_peak: None,
    };
    // Room past what the release build needs may be what the test build
    // needs: measure that too before calling it too much.
    let loose = |peak: Option<u32>, room: u32| peak.is_some_and(|peak| room > too_much(peak, None));
    if loose(measured.heap_peak, measured.heap_room.unwrap_or(0))
        || loose(measured.stack_peak, measured.stack_room)
    {
        let test = test_peaks(project)?;
        measured.test_heap_peak = Some(test.most.heap);
        measured.test_stack_peak = Some(test.most.stack);
    }
    Ok((measured, peaks))
}

/// The walks' peaks on the test build, as they are on the release build.
fn test_peaks(project: &Project) -> Result<Peaks> {
    let image = project.test_image();
    let footprint = Footprint::of_build(project, &project.test_elf(), &image, 0)?;
    measure(
        project,
        &image,
        Some(&image),
        &footprint,
        &Selection::default(),
    )
}
