use std::time::Duration;

use crate::runtime::options::Paint;
use crate::testing::workers::{Job, side_by_side};

/// A job that says which walk it is.
fn job(walk: usize) -> Job {
    Job::Steps {
        root: String::new(),
        spec: String::new(),
        walk,
        release: String::new(),
        labels: None,
        size: String::new(),
        paint: Paint {
            heap_start: 0,
            heap_length: 0,
            stack_start: 0,
        },
    }
}

fn walk_of(job: &Job) -> usize {
    match job {
        Job::Steps { walk, .. } | Job::Walk { walk, .. } => *walk,
    }
}

/// The first walks take longest, so they end last: they are still taken first.
#[test]
fn answers_are_taken_in_the_jobs_order_however_they_end() {
    let jobs: Vec<Job> = (0..12).map(job).collect();
    let away = |job: &Job| {
        let walk = walk_of(job);
        std::thread::sleep(Duration::from_millis(u64::try_from(12 - walk).unwrap() * 3));
        Ok(walk * 10)
    };
    let mut taken = Vec::new();
    let here = |_: usize| -> Result<usize, String> { panic!("side by side, nothing runs here") };
    side_by_side(
        &jobs,
        4,
        here,
        || away,
        |index, answer| {
            taken.push((index, answer));
            Ok::<(), ()>(())
        },
    )
    .unwrap();
    let wanted: Vec<_> = (0..12).map(|walk| (walk, Ok(walk * 10))).collect();
    assert_eq!(taken, wanted);
}

#[test]
fn one_worker_runs_each_here_in_turn_and_a_failed_take_stops() {
    let jobs: Vec<Job> = (0..5).map(job).collect();
    let away = |_: &Job| -> Result<usize, String> { panic!("one worker runs nothing away") };
    let mut taken = Vec::new();
    let stopped = side_by_side(
        &jobs,
        1,
        Ok,
        || away,
        |index, answer| {
            taken.push(answer);
            if index == 2 { Err("stop") } else { Ok(()) }
        },
    );
    assert_eq!(stopped, Err("stop"));
    assert_eq!(taken, [Ok(0), Ok(1), Ok(2)]);
    let mut count = 0;
    side_by_side(
        &jobs,
        3,
        Ok,
        || |job: &Job| Err::<usize, _>(format!("walk {}", walk_of(job))),
        |index, answer| {
            assert_eq!(answer, Err(format!("walk {index}")));
            count += 1;
            Ok::<(), ()>(())
        },
    )
    .unwrap();
    assert_eq!(count, 5);
}
