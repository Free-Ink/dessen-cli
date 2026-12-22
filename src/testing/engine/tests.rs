use crate::testing::engine::golden::app_name;
use crate::testing::engine::listing::rule_of;
use crate::testing::engine::numbers::coordinate;
use crate::testing::engine::trace_text::{dedupe, without_frame};

#[test]
fn coordinates_as_the_scenario_files_write_them() {
    assert_eq!(coordinate("50%", 480), 240);
    assert_eq!(coordinate("33.3%", 800), 266);
    assert_eq!(coordinate("173", 480), 173);
    assert_eq!(coordinate("-3", 480), -3);
}

#[test]
fn a_rule_is_a_problem_up_to_its_detail() {
    assert_eq!(
        rule_of("[bar] the bar starts at y=7, not 8: text ..."),
        "[bar] the bar starts at y=7, not 8"
    );
    assert_eq!(rule_of("frame 2: [fit] text box 17 px tall"), "frame 2");
    assert_eq!(
        rule_of("differs from x:\n        - a (b)"),
        "differs from x\n        - a "
    );
    assert_eq!(without_frame("frame 12: [text] x"), "[text] x");
    assert_eq!(without_frame("frame x: y"), "frame x: y");
}

#[test]
fn problems_on_every_frame_are_said_once() {
    let problems = dedupe(vec![
        "frame 1: [fit] a".into(),
        "frame 2: [fit] a".into(),
        "frame 2: [fit] b".into(),
    ]);
    assert_eq!(problems, ["frame 1: [fit] a", "frame 2: [fit] b"]);
}

#[test]
fn app_names() {
    assert_eq!(app_name("nook_xpui"), "nook");
    assert_eq!(app_name("_xpui"), "_xpui");
    assert_eq!(app_name("hello"), "hello");
}

#[test]
fn back_is_the_arrow_drawn_or_else_the_way_back_reported() {
    use crate::testing::checks::tests::op;
    use crate::testing::engine::drive::find_back;
    use crate::testing::trace::Frame;
    use crate::testing::trace::described::parse_described;

    let arrow = Frame::new(vec![
        op("line 20,20 - 30,30 w3 c4"),
        op("line 20,40 - 30,30 w3 c4"),
        op("line 20,30 - 44,30 w3 c4"),
    ]);
    assert_eq!(find_back(&arrow, 200), Ok((32, 30)));

    // An xpui bar: its arrow is 1 px rows, and it reports its way back.
    let mut reported = Frame::new(vec![op("line 22,30 - 40,30 w1 c4")]);
    reported.reports =
        vec![parse_described("describe 16,8 176x50 button role=back | How to Play").unwrap()];
    assert_eq!(
        find_back(&reported, 200),
        Ok((41, 33)),
        "its leading square"
    );

    // Not a way back, or below the bar: nothing to tap.
    let mut other = Frame::new(Vec::new());
    other.reports = vec![
        parse_described("describe 16,8 100x50 button style=bordered | New").unwrap(),
        parse_described("describe 16,300 100x50 button role=back | Low").unwrap(),
    ];
    assert!(find_back(&other, 200).is_err());
}

#[test]
fn a_label_is_drawn_text_or_else_a_reported_button_name() {
    use crate::testing::checks::tests::op;
    use crate::testing::engine::drive::find_label;
    use crate::testing::trace::Frame;
    use crate::testing::trace::described::parse_described;

    // An icon button draws no words: its name is only in the report.
    let mut icons = Frame::new(vec![op("line 22,30 - 40,30 w1 c4")]);
    icons.reports = vec![
        parse_described("describe 400,8 50x50 button style=icon | Search").unwrap(),
        parse_described("describe 340,8 50x50 button style=icon | Add").unwrap(),
    ];
    assert_eq!(find_label(&icons, "Search"), Ok((425, 33)));
    assert_eq!(find_label(&icons, "Add"), Ok((365, 33)));

    // Drawn text wins over a reported name.
    let mut both = icons.clone();
    both.ops.push(op(
        "text 10,100 80x20 f0 left c4 m1 ink 10,100 80x20 | Search",
    ));
    assert_eq!(find_label(&both, "Search"), Ok((50, 110)));

    // Neither: the error names what is there.
    let missing = find_label(&icons, "Next").unwrap_err();
    assert!(
        missing.contains("Search") && missing.contains("Add"),
        "{missing}"
    );
}

#[test]
fn a_label_a_clip_hides_is_not_tapped() {
    use crate::testing::checks::tests::op;
    use crate::testing::engine::drive::find_label;
    use crate::testing::trace::Frame;

    let frame = Frame::new(vec![
        op("clip 0,100 480x200"),
        op("text 10,90 80x20 f0 left c4 m1 ink 10,90 80x20 | Cut"),
        op("text 10,400 80x20 f0 left c4 m1 ink 10,400 80x20 | Hidden"),
    ]);
    assert_eq!(find_label(&frame, "Cut"), Ok((50, 105)), "the shown part");
    assert!(find_label(&frame, "Hidden").is_err());
}

/// Two scenario files of one app share its golden folder: an update from
/// either, run alone or one after the other as `dsn test --update` runs them,
/// keeps the other's goldens and walks.txt lines. A file of another app
/// beside them adds nothing.
#[test]
fn an_update_from_one_scenario_file_keeps_the_others_goldens() {
    use std::fs;

    use crate::testing::goldens::{Drawn, Goldens};
    use crate::testing::spec::read_spec;

    let folder = std::env::temp_dir().join(format!("dessen-test-two-files-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    let files = [
        (
            "browse.scenarios",
            "app = demo\nwalk root :\nwalk help : c\n",
        ),
        ("long.scenarios", "app = demo\nwalk end : n\n"),
        ("other.scenarios", "app = other\nwalk stray :\n"),
    ];
    for (name, text) in files {
        fs::write(folder.join(name), text).unwrap();
    }
    let spec = |name: &str| read_spec(&folder.join(name).to_string_lossy()).unwrap();
    let (browse, long) = (spec("browse.scenarios"), spec("long.scenarios"));
    let drawn = |walk: &str| Drawn {
        png: walk.as_bytes().to_vec(),
        elements: format!("{walk}\n"),
        ending: "waiting".into(),
    };
    for (spec, walks) in [
        (&browse, &["root", "help"][..]),
        (&long, &["end"]),
        (&browse, &["root", "help"]),
    ] {
        let mut goldens = Goldens::open(&spec.golden_root(), &spec.app, "480x800");
        for walk in walks {
            goldens.record(walk, drawn(walk));
        }
        goldens
            .save(&super::golden_walks(spec, "480x800"), true, "0.1.0")
            .unwrap();
    }

    let goldens = Goldens::open(&browse.golden_root(), "demo", "480x800");
    let lines: Vec<String> = goldens
        .index
        .iter()
        .map(|entry| format!("{} {} {}", entry.walk, entry.screen, entry.ending))
        .collect();
    assert_eq!(
        lines,
        ["root root waiting", "help help waiting", "end end waiting"]
    );
    let mut kept: Vec<String> = fs::read_dir(goldens.dir())
        .unwrap()
        .map(|file| file.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    kept.sort();
    assert_eq!(
        kept,
        [
            "end.elements",
            "end.png",
            "help.elements",
            "help.png",
            "root.elements",
            "root.png",
            "version",
            "walks.txt"
        ]
    );
    let _ = fs::remove_dir_all(&folder);
}

/// A run of the screen tests in a folder of its own: a hand-made image that
/// clears the screen and waits, and a scenario file with one walk at three
/// sizes. Its golden folder is `tests/golden/blank/`.
mod golden_sizes {
    use std::fs;
    use std::path::PathBuf;

    use crate::runtime::session::tests::encode::{BACK_TWO, CALL, add_immediate};
    use crate::runtime::session::tests::one_at_a_time;
    use crate::testing::engine::options::Options;
    use crate::testing::engine::run;

    struct Folder {
        root: PathBuf,
    }

    impl Folder {
        fn new(name: &str) -> Folder {
            let root = std::env::temp_dir()
                .join(format!("dsn-golden-sizes-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(root.join("tests")).unwrap();
            fs::write(root.join("blank.bin"), blank_image()).unwrap();
            fs::write(
                root.join("tests/blank.scenarios"),
                "app = blank\nsizes = 480x800 552x768 800x480\nwalk root skip=screen,fit,text :\n",
            )
            .unwrap();
            Folder { root }
        }

        /// The screen tests at `goldens`: the exit code and what they printed.
        fn run(&self, goldens: &[&str], update: bool) -> (i32, String) {
            let options = Options {
                root: self.root.to_string_lossy().into_owned(),
                update,
                goldens: goldens.iter().map(ToString::to_string).collect(),
                files: vec![(
                    self.root
                        .join("tests/blank.scenarios")
                        .to_string_lossy()
                        .into_owned(),
                    self.root.join("blank.bin").to_string_lossy().into_owned(),
                )],
                version: "0.0.1".into(),
                ..Options::default()
            };
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let code = run(&options, &mut out, &mut err).unwrap();
            assert!(err.is_empty(), "{}", String::from_utf8_lossy(&err));
            (code, String::from_utf8_lossy(&out).into_owned())
        }

        fn goldens(&self) -> PathBuf {
            self.root.join("tests/golden/blank")
        }

        fn golden_files(&self) -> Vec<String> {
            let mut names: Vec<String> = fs::read_dir(self.goldens())
                .unwrap()
                .map(|file| file.unwrap().file_name().to_string_lossy().into_owned())
                .collect();
            names.sort();
            names
        }

        fn kept(&self, picture: &str) -> bool {
            self.root
                .join("build/screens/blank")
                .join(picture)
                .is_file()
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    /// `clear()`, `refresh()`, then `wait_event()` forever.
    fn blank_image() -> Vec<u8> {
        let call_number = 17;
        let code = [
            add_immediate(call_number, 0, 16),
            CALL,
            add_immediate(call_number, 0, 2),
            CALL,
            add_immediate(call_number, 0, 1),
            CALL,
            BACK_TWO,
        ];
        let header = [0x314e_5344_u32, 4096, 16, 1];
        header
            .iter()
            .chain(code.iter())
            .flat_map(|word| word.to_le_bytes())
            .collect()
    }

    #[test]
    fn each_golden_size_is_written_then_compared() {
        let _turn = one_at_a_time();
        let folder = Folder::new("both");
        let both = ["480x800", "552x768"];
        let (code, out) = folder.run(&both, false);
        assert_eq!(code, 1, "{out}");
        for golden in ["root.png", "root@552x768.png"] {
            let path = folder.goldens().join(golden);
            let written = format!(
                "new golden written, look at it and run again: {}",
                path.display()
            );
            assert!(out.contains(&written), "{out}");
        }
        assert_eq!(
            folder.golden_files(),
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
        assert!(folder.kept("root@800x480.png"), "no golden at 800x480");
        assert!(!folder.kept("root@552x768.png"), "a golden at 552x768");
        let (code, out) = folder.run(&both, false);
        assert_eq!(code, 0, "{out}");

        // The 552x768 golden is compared: one of another size fails it.
        let tall = fs::read(folder.goldens().join("root.png")).unwrap();
        fs::write(folder.goldens().join("root@552x768.png"), &tall).unwrap();
        let (code, out) = folder.run(&both, false);
        assert_eq!(code, 1, "{out}");
        assert!(out.contains("FAIL  blank/root@552x768"), "{out}");
        assert!(!out.contains("FAIL  blank/root@480x800"), "{out}");
        assert!(out.contains("the picture changed size"), "{out}");

        // --update rewrites it and drops a 552x768 golden no walk ends on.
        fs::write(folder.goldens().join("gone@552x768.png"), &tall).unwrap();
        fs::write(folder.goldens().join("gone@552x768.elements"), "").unwrap();
        let index = folder.goldens().join("walks@552x768.txt");
        let listed = fs::read_to_string(&index).unwrap();
        fs::write(&index, format!("{listed}gone gone waiting\n")).unwrap();
        let (code, out) = folder.run(&both, true);
        assert_eq!(code, 0, "{out}");
        assert!(out.contains("golden updated"), "{out}");
        assert!(
            !folder
                .golden_files()
                .iter()
                .any(|name| name.starts_with("gone"))
        );
        assert_eq!(fs::read_to_string(&index).unwrap(), listed);
        assert_ne!(
            fs::read(folder.goldens().join("root@552x768.png")).unwrap(),
            tall
        );
        let (code, out) = folder.run(&both, false);
        assert_eq!(code, 0, "{out}");
    }

    #[test]
    fn unset_only_480x800_has_goldens() {
        let _turn = one_at_a_time();
        let folder = Folder::new("unset");
        let (code, out) = folder.run(&["480x800"], false);
        assert_eq!(code, 1, "{out}");
        assert_eq!(
            folder.golden_files(),
            ["root.elements", "root.png", "version", "walks.txt"]
        );
        assert!(folder.kept("root@552x768.png"));
        assert!(folder.kept("root@800x480.png"));
        assert_eq!(folder.run(&["480x800"], false).0, 0);
    }
}
