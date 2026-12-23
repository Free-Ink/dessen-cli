use crate::testing::engine::steps::Step;
use crate::testing::peaks::screens::{reported_title, screen_title};
use crate::testing::peaks::text::text;
use crate::testing::peaks::{ScreenPeak, StepPeak, summarize, walk_peaks};
use crate::testing::player::StepUse;
use crate::testing::trace::Run;
use crate::testing::trace::reading::read_run;

fn run(lines: &[&str]) -> Run {
    let lines: Vec<String> = lines.iter().map(ToString::to_string).collect();
    read_run(&lines).expect("a trace")
}

fn step(event: &str, lines: &[&str], heap: u32, stack: u32, instructions: u64) -> Step {
    Step {
        event: event.into(),
        used: StepUse {
            heap,
            stack,
            instructions,
            heap_alone: true,
        },
        run: run(lines),
        title: None,
    }
}

/// A screen with `title` in its bar, a detail right of it, and a body.
fn screen(title: &str) -> Vec<String> {
    vec![
        "# line heights 20 24 20".into(),
        "text 300,8 100x40 f0 left c4 m1 | detail".into(),
        format!("text 40,8 200x40 f1 left c4 m1 bold | {title}"),
        "text 40,300 200x20 f0 left c4 m1 | Body text".into(),
        "refresh".into(),
    ]
}

#[test]
fn a_screen_is_named_by_the_first_text_in_its_bar() {
    let lines = screen("Catalogs");
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    assert_eq!(screen_title(&run(&lines)).as_deref(), Some("Catalogs"));
    // Text below the bar (8 + 24 + 16 = 48) is not a title.
    let low = run(&[
        "# line heights 20 24 20",
        "text 10,60 50x20 f0 left c4 m1 | Low",
        "refresh",
    ]);
    assert_eq!(screen_title(&low), None);
    // A title cut short, its `…` drawn right after it, and a detail after a gap.
    let cut = run(&[
        "# line heights 18 34 43",
        "text 16,16 464x34 f1 left c4 m1 bold ink 16,16 28x34 | Ca",
        "text 44,16 436x34 f1 left c4 m1 bold ink 44,16 18x34 | …",
        "text 79,16 401x34 f1 left c4 m1 ink 79,16 14x34 | 1",
        "refresh",
    ]);
    assert_eq!(screen_title(&cut).as_deref(), Some("Ca…"));
    // Nothing refreshed: no screen yet.
    assert_eq!(
        screen_title(&run(&["text 10,8 50x20 f0 left c4 m1 | Drawn"])),
        None
    );
}

#[test]
fn a_step_that_draws_nothing_keeps_the_screen_before() {
    let catalogs = screen("Catalogs");
    let feed = screen("Feed");
    let catalogs: Vec<&str> = catalogs.iter().map(String::as_str).collect();
    let feed: Vec<&str> = feed.iter().map(String::as_str).collect();
    let steps = [
        step("start", &catalogs, 1_336, 2_520, 90_000),
        step("n", &[], 1_336, 1_200, 4_000),
        step("c", &feed, 10_480, 4_836, 700_000),
    ];
    let walk = walk_peaks("opds", "feed", "480x800", &steps);
    let screens: Vec<&str> = walk.steps.iter().map(|step| step.screen.as_str()).collect();
    assert_eq!(screens, ["Catalogs", "Catalogs", "Feed"]);
    assert!(walk.heap_alone);
    assert_eq!(
        walk.steps[2],
        StepPeak {
            event: "c".into(),
            screen: "Feed".into(),
            heap: 10_480,
            stack: 4_836,
            instructions: 700_000,
        }
    );
}

#[test]
fn screens_keep_the_most_one_step_used_and_where() {
    let catalogs = screen("Catalogs");
    let catalogs: Vec<&str> = catalogs.iter().map(String::as_str).collect();
    let first = walk_peaks(
        "opds",
        "browse",
        "480x800",
        &[
            step("start", &catalogs, 1_000, 3_000, 50),
            step("n", &[], 2_000, 1_000, 70),
        ],
    );
    let second = walk_peaks(
        "opds",
        "wide",
        "800x480",
        &[step("start", &catalogs, 1_500, 3_500, 60)],
    );
    let peaks = summarize(Some(16_384), 6_144, vec![first, second]);
    assert_eq!(
        peaks.screens,
        [ScreenPeak {
            screen: "Catalogs".into(),
            heap: 2_000,
            stack: 3_500,
            instructions: 70,
            steps: 3,
        }]
    );
    assert_eq!(peaks.most.heap_at, "opds/browse@480x800 n");
    assert_eq!(peaks.most.stack_at, "opds/wide@800x480 start");
    let shown = text(&peaks);
    assert!(
        shown.contains("most: heap 2,000 B of 16,384 B (opds/browse@480x800 n)"),
        "{shown}"
    );
    assert!(shown.contains("stack 3,500 B of 6,144 B"), "{shown}");
    assert!(
        shown.contains("  Catalogs  heap   2,000 B  stack   3,500 B"),
        "{shown}"
    );
}

/// A bar cut short at 480 px: `Ca…` drawn, `Catalogs` reported (the test
/// image's `describe` line).
fn cut_screen() -> Vec<&'static str> {
    vec![
        "# line heights 18 34 43",
        "describe 16,8 448x50 bar pushed=no detail=1%20catalog title=shown | Catalogs",
        "text 16,16 464x34 f1 left c4 m1 bold ink 16,16 28x34 | Ca",
        "text 44,16 436x34 f1 left c4 m1 bold ink 44,16 18x34 | …",
        "refresh",
    ]
}

#[test]
fn a_title_cut_short_at_480_px_is_still_its_screen() {
    let cut = run(&cut_screen());
    assert_eq!(screen_title(&cut).as_deref(), Some("Ca…"));
    assert_eq!(reported_title(&cut).as_deref(), Some("Catalogs"));
    let wide = screen("Catalogs");
    let wide: Vec<&str> = wide.iter().map(String::as_str).collect();
    let reported = |mut step: Step| {
        step.title = reported_title(&step.run);
        step
    };
    let narrow = walk_peaks(
        "opds",
        "browse",
        "480x800",
        &[reported(step("start", &cut_screen(), 1_000, 3_000, 50))],
    );
    let landscape = walk_peaks(
        "opds",
        "browse",
        "1448x1072",
        &[reported(step("start", &wide, 1_200, 2_000, 60))],
    );
    let peaks = summarize(None, 6_144, vec![narrow, landscape]);
    assert_eq!(
        peaks.screens,
        [ScreenPeak {
            screen: "Catalogs".into(),
            heap: 1_200,
            stack: 3_000,
            instructions: 60,
            steps: 2,
        }]
    );
    // Without the test image, only the drawn title: two rows.
    let drawn = walk_peaks(
        "opds",
        "browse",
        "480x800",
        &[step("start", &cut_screen(), 1_000, 3_000, 50)],
    );
    assert_eq!(drawn.steps[0].screen, "Ca…");
}

/// The peaks' key changes with the scenario file, a fixture it names and
/// the image, and with nothing else.
#[test]
fn the_kept_peaks_key_follows_what_they_come_from() {
    use crate::runtime::options::Paint;
    use crate::testing::peaks::Selection;
    use crate::testing::peaks::cache::{Inputs, key};
    use crate::testing::spec::read_spec;

    let folder = std::env::temp_dir().join(format!("dsn-peaks-key-{}", std::process::id()));
    let fixture = folder.join("fixtures/log");
    std::fs::create_dir_all(&fixture).unwrap();
    let scenarios = folder.join("app.scenarios");
    let image = folder.join("app.bin");
    let write = |path: &std::path::Path, text: &str| std::fs::write(path, text).unwrap();
    write(&scenarios, "app = x\nwalk root fs=fixtures/log :\n");
    write(&fixture.join("a.txt"), "one");
    write(&image, "image");
    let selection = Selection::default();
    let now = || {
        let specs = [read_spec(&scenarios.to_string_lossy()).unwrap()];
        key(&Inputs {
            root: &folder,
            image: &image,
            labels: None,
            paint: Paint {
                heap_start: 1,
                heap_length: 2,
                stack_start: 3,
            },
            heap_room: None,
            stack_room: 4,
            selection: &selection,
            specs: &specs,
        })
        .unwrap()
    };
    let first = now();
    assert_eq!(now(), first, "nothing changed");
    write(&fixture.join("a.txt"), "two");
    let fixture_changed = now();
    assert_ne!(fixture_changed, first);
    write(&scenarios, "app = x\nwalk root fs=fixtures/log : n\n");
    let walk_changed = now();
    assert_ne!(walk_changed, fixture_changed);
    write(&image, "image 2");
    assert_ne!(now(), walk_changed);
    std::fs::remove_dir_all(&folder).unwrap();
}
