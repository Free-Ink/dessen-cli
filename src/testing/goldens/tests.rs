use std::fs;
use std::path::PathBuf;

use crate::testing::checks::elements::elements_text;
use crate::testing::checks::tests::text;
use crate::testing::goldens::{Drawn, Goldens, Shared};
use crate::testing::trace::Frame;

struct Store {
    root: PathBuf,
}

impl Store {
    fn new(name: &str) -> Self {
        let root =
            std::env::temp_dir().join(format!("dessen-test-goldens-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        Store { root }
    }
    fn open(&self) -> Goldens {
        Goldens::open(&self.root, "app", "480x800")
    }
    fn files(&self) -> Vec<String> {
        let mut out: Vec<String> = fs::read_dir(self.root.join("app"))
            .unwrap()
            .map(|file| file.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        out.sort();
        out
    }
    fn index(goldens: &Goldens) -> Vec<String> {
        goldens
            .index
            .iter()
            .map(|entry| format!("{} {} {}", entry.walk, entry.screen, entry.ending))
            .collect()
    }
}

impl Drop for Store {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn screen(png: &str, labels: &[&str], ending: &str) -> Drawn {
    let ops = labels
        .iter()
        .zip((0..).map(|row| 30 * row))
        .map(|(label, top)| text(10, top, 50, label, 18))
        .collect();
    Drawn {
        png: png.as_bytes().to_vec(),
        elements: elements_text(&Frame::new(ops)),
        ending: ending.into(),
    }
}

fn fresh(items: &[(&str, Drawn)]) -> Vec<(String, Drawn)> {
    items
        .iter()
        .map(|(walk, drawn)| ((*walk).to_string(), drawn.clone()))
        .collect()
}

fn order(walks: &[&str]) -> Vec<String> {
    walks.iter().map(ToString::to_string).collect()
}

#[test]
fn walks_on_the_same_screen_share_one_file_named_after_the_first() {
    let store = Store::new("share");
    let mut goldens = store.open();
    goldens.fresh = fresh(&[
        ("root", screen("1", &["Home"], "waiting")),
        ("back", screen("1", &["Home"], "waiting")),
        ("help", screen("2", &["Help"], "waiting")),
    ]);
    goldens
        .save(&order(&["root", "help", "back"]), false, "0.1.0")
        .unwrap();
    assert_eq!(
        store.files(),
        [
            "help.elements",
            "help.png",
            "root.elements",
            "root.png",
            "version",
            "walks.txt"
        ]
    );
    assert_eq!(
        Store::index(&store.open()),
        [
            "root root waiting",
            "help help waiting",
            "back root waiting"
        ]
    );
}

#[test]
fn a_walk_that_leaves_shares_the_screen_it_left_from() {
    let store = Store::new("leave");
    let mut goldens = store.open();
    goldens.fresh = fresh(&[
        ("root", screen("1", &["Home"], "waiting")),
        ("leave", screen("1", &["Home"], "[launch reader /a b.epub]")),
    ]);
    goldens
        .save(&order(&["root", "leave"]), false, "0.1.0")
        .unwrap();
    assert_eq!(
        store.files(),
        ["root.elements", "root.png", "version", "walks.txt"]
    );
    assert_eq!(
        Store::index(&store.open()),
        ["root root waiting", "leave root [launch reader /a b.epub]"]
    );
    assert_eq!(
        store.open().screen("leave").unwrap().ending,
        "[launch reader /a b.epub]"
    );
}

#[test]
fn without_update_a_recorded_screen_is_kept() {
    let store = Store::new("kept");
    let mut goldens = store.open();
    goldens.fresh = fresh(&[("root", screen("1", &["Home"], "waiting"))]);
    goldens.save(&order(&["root"]), false, "0.1.0").unwrap();
    let mut goldens = store.open();
    goldens.fresh = fresh(&[("root", screen("changed", &["Home"], "waiting"))]);
    goldens.save(&order(&["root"]), false, "0.1.0").unwrap();
    assert_eq!(store.open().screen("root").unwrap().png, b"1");
    goldens.save(&order(&["root"]), true, "0.1.0").unwrap();
    assert_eq!(store.open().screen("root").unwrap().png, b"changed");
}

#[test]
fn a_screen_no_walk_ends_on_is_removed_and_old_traces_with_it() {
    let store = Store::new("removed");
    let mut goldens = store.open();
    goldens.fresh = fresh(&[
        ("root", screen("1", &["Home"], "waiting")),
        ("help", screen("2", &["Help"], "waiting")),
    ]);
    goldens
        .save(&order(&["root", "help"]), false, "0.1.0")
        .unwrap();
    fs::write(store.root.join("app/root@480x800.trace"), "old\n").unwrap();
    let mut goldens = store.open();
    goldens.fresh = fresh(&[("help", screen("1", &["Home"], "waiting"))]);
    goldens
        .save(&order(&["root", "help"]), true, "0.1.0")
        .unwrap();
    assert_eq!(
        store.files(),
        ["root.elements", "root.png", "version", "walks.txt"]
    );
    assert_eq!(
        Store::index(&store.open()),
        ["root root waiting", "help root waiting"]
    );
}

#[test]
fn without_update_nothing_recorded_is_dropped() {
    let store = Store::new("dropped");
    let mut goldens = store.open();
    goldens.fresh = fresh(&[
        ("root", screen("1", &["Home"], "waiting")),
        ("help", screen("2", &["Help"], "waiting")),
    ]);
    goldens
        .save(&order(&["root", "help"]), false, "0.1.0")
        .unwrap();
    fs::write(store.root.join("app/stray.trace"), "kept\n").unwrap();
    let mut goldens = store.open(); // a scenario file that no longer lists help
    goldens.fresh = fresh(&[("root", screen("1", &["Home"], "waiting"))]);
    goldens.save(&order(&["root"]), false, "0.1.0").unwrap();
    assert_eq!(
        store.files(),
        [
            "help.elements",
            "help.png",
            "root.elements",
            "root.png",
            "stray.trace",
            "version",
            "walks.txt"
        ]
    );
    assert_eq!(
        Store::index(&store.open()),
        ["root root waiting", "help help waiting"]
    );
}

#[test]
fn a_run_with_nothing_at_the_golden_size_writes_nothing() {
    let store = Store::new("nothing");
    let mut goldens = store.open();
    goldens.fresh = fresh(&[("root", screen("1", &["Home"], "waiting"))]);
    goldens.save(&order(&["root"]), false, "0.1.0").unwrap();
    let before = store.files();
    store.open().save(&[], true, "0.1.0").unwrap();
    assert_eq!(store.files(), before);
    assert_eq!(Store::index(&store.open()), ["root root waiting"]);
}

#[test]
fn goldens_record_who_drew_them_on_a_new_screen_and_on_update_not_on_a_plain_run() {
    let store = Store::new("stamp");
    let mut goldens = store.open();
    assert_eq!(goldens.drawn_by, "");
    goldens.fresh = fresh(&[("root", screen("1", &["Home"], "waiting"))]);
    goldens.save(&order(&["root"]), false, "0.1.0").unwrap();
    assert_eq!(store.open().drawn_by, "dessen 0.1.0");
    let mut goldens = store.open();
    goldens.fresh = fresh(&[("root", screen("2", &["Home"], "waiting"))]);
    goldens.save(&order(&["root"]), false, "0.2.0").unwrap(); // nothing new, no update: the stamp stays
    assert_eq!(store.open().drawn_by, "dessen 0.1.0");
    let mut goldens = store.open();
    goldens.fresh = fresh(&[("root", screen("2", &["Home"], "waiting"))]);
    goldens.save(&order(&["root"]), true, "0.2.0").unwrap();
    assert_eq!(store.open().drawn_by, "dessen 0.2.0");
}

#[test]
fn a_walk_not_yet_listed_finds_its_screen() {
    let store = Store::new("known");
    let mut goldens = store.open();
    goldens.fresh = fresh(&[("root", screen("1", &["Home"], "waiting"))]);
    goldens.save(&order(&["root"]), false, "0.1.0").unwrap();
    let goldens = store.open();
    assert_eq!(
        goldens.known(&screen("1", &["Home"], "waiting")).as_deref(),
        Some("root")
    );
    assert_eq!(goldens.known(&screen("2", &["Home"], "waiting")), None);
}

#[test]
fn a_first_run_names_a_shared_screen_as_saving_will() {
    let store = Store::new("first-run");
    let mut goldens = store.open();
    goldens.record("root", screen("1", &["Home"], "waiting"));
    goldens.record("help", screen("2", &["Help"], "waiting"));
    goldens.record("leave", screen("1", &["Home"], "[exit 0]"));
    let leave = goldens.drawn_now("leave").unwrap().clone();
    assert_eq!(
        goldens.shared("leave", &leave),
        Some(Shared::ThisRun("root".into()))
    );
    assert_eq!(goldens.shared("root", &leave), None, "only an earlier walk");
    let names = ["root", "help", "leave"].map(|walk| goldens.screen_name(walk));
    assert_eq!(names, ["root", "help", "root"]);
    goldens
        .save(&order(&["root", "help", "leave"]), false, "0.1.0")
        .unwrap();
    let saved = store.open();
    assert_eq!(
        ["root", "help", "leave"].map(|walk| saved.screen_name(walk)),
        names,
        "the second run names them the same"
    );
}

#[test]
fn a_new_walk_on_a_recorded_screen_shares_it() {
    let store = Store::new("recorded");
    let mut goldens = store.open();
    goldens.record("root", screen("1", &["Home"], "waiting"));
    goldens.save(&order(&["root"]), false, "0.1.0").unwrap();
    let mut goldens = store.open();
    goldens.record("back", screen("1", &["Home"], "waiting"));
    let back = goldens.drawn_now("back").unwrap().clone();
    assert_eq!(
        goldens.shared("back", &back),
        Some(Shared::Recorded("root".into()))
    );
    assert_eq!(goldens.screen_name("back"), "root");
}

#[test]
fn recording_a_walk_again_keeps_its_place() {
    let store = Store::new("record-again");
    let mut goldens = store.open();
    goldens.record("root", screen("1", &["Home"], "waiting"));
    goldens.record("help", screen("2", &["Help"], "waiting"));
    goldens.record("root", screen("3", &["Home"], "waiting"));
    let walks: Vec<&str> = goldens
        .fresh
        .iter()
        .map(|(walk, _)| walk.as_str())
        .collect();
    assert_eq!(walks, ["root", "help"]);
    assert_eq!(goldens.drawn_now("root").unwrap().png, b"3");
}

/// Goldens at another size sit beside the 480x800 ones, the size before each
/// extension; a save or an update at one size leaves the other's alone.
#[test]
fn another_size_keeps_its_goldens_beside_and_apart() {
    let store = Store::new("sizes");
    let at = |size: &str| Goldens::open(&store.root, "app", size);
    let mut tall = at("480x800");
    tall.fresh = fresh(&[("root", screen("1", &["Home"], "waiting"))]);
    tall.save(&order(&["root"]), false, "0.1.0").unwrap();
    let mut wide = at("552x768");
    wide.fresh = fresh(&[
        ("root", screen("2", &["Home"], "waiting")),
        ("help", screen("3", &["Help"], "waiting")),
        ("back", screen("2", &["Home"], "waiting")),
    ]);
    wide.save(&order(&["root", "help", "back"]), false, "0.2.0")
        .unwrap();
    assert_eq!(
        store.files(),
        [
            "help@552x768.elements",
            "help@552x768.png",
            "root.elements",
            "root.png",
            "root@552x768.elements",
            "root@552x768.png",
            "version",
            "version@552x768",
            "walks.txt",
            "walks@552x768.txt"
        ]
    );
    assert_eq!(Store::index(&at("480x800")), ["root root waiting"]);
    assert_eq!(
        Store::index(&at("552x768")),
        [
            "root root waiting",
            "help help waiting",
            "back root waiting"
        ]
    );
    assert_eq!(at("480x800").screen("root").unwrap().png, b"1");
    assert_eq!(at("552x768").screen("back").unwrap().png, b"2");
    assert_eq!(at("480x800").drawn_by, "dessen 0.1.0");
    assert_eq!(at("552x768").drawn_by, "dessen 0.2.0");

    // An update at 480x800 drops none of 552x768's; one at 552x768 drops
    // its own goldens of walks that are gone.
    let mut tall = at("480x800");
    tall.fresh = fresh(&[("root", screen("1", &["Home"], "waiting"))]);
    tall.save(&order(&["root"]), true, "0.2.0").unwrap();
    assert!(store.files().contains(&"help@552x768.png".to_string()));
    let mut wide = at("552x768");
    wide.fresh = fresh(&[("root", screen("2", &["Home"], "waiting"))]);
    wide.save(&order(&["root"]), true, "0.2.0").unwrap();
    assert_eq!(
        store.files(),
        [
            "root.elements",
            "root.png",
            "root@552x768.elements",
            "root@552x768.png",
            "version",
            "version@552x768",
            "walks.txt",
            "walks@552x768.txt"
        ]
    );
}
