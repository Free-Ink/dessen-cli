//! Walks run side by side in copies of dsn (`dsn worker`, a command the
//! help leaves out), one per core, each running one walk after another:
//! the runtime keeps one session per process, so processes are how walks
//! share the machine's cores. The answers are taken in the walks' order, so
//! what is printed reads as when they ran one after another.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, ExitCode, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::runtime::options::Paint;
use crate::testing::engine::options::Options;
use crate::testing::{engine, peaks};

/// One walk at one size, for a worker: the scenario file it is in (read
/// again there), its place in it, and what to run it on.
#[derive(Clone, Serialize, Deserialize)]
pub enum Job {
    /// Run and checked, as `dsn test` does before the goldens.
    Walk {
        options: Options,
        spec: String,
        walk: usize,
        image: String,
        size: String,
    },
    /// Measured a step at a time, as `dsn test --peaks` does.
    Steps {
        root: String,
        spec: String,
        walk: usize,
        release: String,
        labels: Option<String>,
        size: String,
        paint: Paint,
    },
}

impl Job {
    /// Runs the job and writes what it gave as JSON: `Ok` with the answer,
    /// or `Err` with why the walk could not run.
    fn answer(&self, out: &mut impl Write) -> serde_json::Result<()> {
        match self {
            Job::Walk {
                options,
                spec,
                walk,
                image,
                size,
            } => serde_json::to_writer(out, &engine::walked(options, spec, *walk, image, size)),
            Job::Steps {
                root,
                spec,
                walk,
                release,
                labels,
                size,
                paint,
            } => serde_json::to_writer(
                out,
                &peaks::stepped(root, spec, *walk, release, labels.as_deref(), size, *paint),
            ),
        }
    }
}

/// How many walks run at once: one per core.
pub fn cores() -> usize {
    std::thread::available_parallelism().map_or(1, usize::from)
}

/// Runs each job, `workers` at once, each in a copy of dsn, and hands every
/// answer to `take` in the jobs' order as soon as it and those before it
/// are in. With one worker (or one job) each runs here, in turn: `here`
/// with the job's place. A `take` that fails stops what has not started.
pub fn in_order<T, E>(
    jobs: &[Job],
    workers: usize,
    here: impl Fn(usize) -> Result<T, String>,
    take: impl FnMut(usize, Result<T, String>) -> Result<(), E>,
) -> Result<(), E>
where
    T: DeserializeOwned + Send,
{
    side_by_side(jobs, workers, here, in_worker::<T>, take)
}

/// [`in_order`], with `away` making, on each worker's thread, how it runs
/// its jobs.
fn side_by_side<T: Send, E, Runs>(
    jobs: &[Job],
    workers: usize,
    here: impl Fn(usize) -> Result<T, String>,
    away: impl Fn() -> Runs + Sync,
    mut take: impl FnMut(usize, Result<T, String>) -> Result<(), E>,
) -> Result<(), E>
where
    Runs: FnMut(&Job) -> Result<T, String>,
{
    if workers <= 1 || jobs.len() <= 1 {
        for index in 0..jobs.len() {
            take(index, here(index))?;
        }
        return Ok(());
    }
    let next = AtomicUsize::new(0);
    let stop = AtomicBool::new(false);
    let (sender, receiver) = mpsc::channel();
    std::thread::scope(|scope| {
        for _ in 0..workers.min(jobs.len()) {
            let sender = sender.clone();
            let (next, stop, away) = (&next, &stop, &away);
            scope.spawn(move || {
                let mut run = away();
                while !stop.load(Ordering::Acquire) {
                    let index = next.fetch_add(1, Ordering::AcqRel);
                    let Some(job) = jobs.get(index) else {
                        break;
                    };
                    if sender.send((index, run(job))).is_err() {
                        break;
                    }
                }
            });
        }
        drop(sender);
        let mut waiting = BTreeMap::new();
        let mut due = 0;
        for (index, answer) in receiver {
            waiting.insert(index, answer);
            while let Some(answer) = waiting.remove(&due) {
                if let Err(error) = take(due, answer) {
                    stop.store(true, Ordering::Release);
                    return Err(error);
                }
                due += 1;
            }
        }
        Ok(())
    })
}

/// Jobs run one after another in one copy of dsn, started at the first and
/// again after one that broke it.
fn in_worker<T: DeserializeOwned>() -> impl FnMut(&Job) -> Result<T, String> {
    let mut worker: Option<Worker> = None;
    move |job| {
        let failed = |error: String| format!("a dsn worker failed: {error}");
        if worker.is_none() {
            worker = Some(Worker::start().map_err(failed)?);
        }
        let ran = worker.as_mut().map(|running| running.run(job));
        match ran {
            Some(Ok(answer)) => answer,
            Some(Err(error)) => {
                worker = None;
                Err(failed(error))
            }
            None => Err(failed("it did not start".into())),
        }
    }
}

/// A copy of dsn (`dsn worker`) that runs jobs: each a line of JSON on its
/// input, its answer a line on its output.
struct Worker {
    child: Child,
    input: Option<ChildStdin>,
    output: BufReader<ChildStdout>,
}

impl Worker {
    fn start() -> Result<Worker, String> {
        let program = std::env::current_exe().map_err(|error| error.to_string())?;
        let mut child = Command::new(program)
            .arg("worker")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(|error| error.to_string())?;
        let (Some(input), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
            return Err("no pipes to it".into());
        };
        Ok(Worker {
            child,
            input: Some(input),
            output: BufReader::new(output),
        })
    }

    /// The job's answer; `Err` when the worker broke (and is done).
    fn run<T: DeserializeOwned>(&mut self, job: &Job) -> Result<Result<T, String>, String> {
        let mut request = serde_json::to_vec(job).map_err(|error| error.to_string())?;
        request.push(b'\n');
        let input = self.input.as_mut().ok_or("its input is closed")?;
        input
            .write_all(&request)
            .and_then(|()| input.flush())
            .map_err(|error| error.to_string())?;
        let mut answer = String::new();
        match self.output.read_line(&mut answer) {
            Ok(0) => Err("it ended".into()),
            Ok(_) => serde_json::from_str(&answer).map_err(|error| error.to_string()),
            Err(error) => Err(error.to_string()),
        }
    }
}

impl Drop for Worker {
    /// Its input closed, it ends.
    fn drop(&mut self) {
        drop(self.input.take());
        let _ = self.child.wait();
    }
}

/// `dsn worker`: jobs read from the input, a line each, until it ends; each
/// answer written out as a line.
pub fn serve() -> ExitCode {
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for request in std::io::stdin().lock().lines() {
        let Ok(request) = request else {
            return ExitCode::FAILURE;
        };
        let written = match serde_json::from_str::<Job>(&request) {
            Ok(job) => job.answer(&mut out),
            Err(error) => serde_json::to_writer(&mut out, &Err::<(), String>(error.to_string())),
        };
        let ended = written
            .map_err(std::io::Error::from)
            .and_then(|()| out.write_all(b"\n"))
            .and_then(|()| out.flush());
        if ended.is_err() {
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests;
