use crate::testing::spec::{Spec, read_spec_text};

fn read(body: &str) -> Result<Spec, String> {
    read_spec_text("x.scenarios", body)
}

#[test]
fn a_scenario_file_reads() {
    let spec = read("app = x  # the app\nboard = touch\nwalk one pushed sizes=480x800 skip=fit expect=\" 2/\" : @\"Keep Playing\" c\n")
        .unwrap();
    assert_eq!(spec.app, "x");
    assert_eq!(spec.walks.len(), 1);
    let walk = &spec.walks[0];
    assert!(walk.pushed && walk.board == "touch" && walk.expect == " 2/" && walk.sizes.len() == 1);
    assert_eq!(walk.events, ["@Keep Playing", "c"]);
}

#[test]
fn a_walk_asks_for_covers() {
    let spec = read("app = x\nwalk shelf covers fs=fixtures/shelf : n\nwalk plain :\n").unwrap();
    let covers: Vec<bool> = spec.walks.iter().map(|walk| walk.covers).collect();
    assert_eq!(covers, [true, false]);
}

#[test]
fn a_walk_names_its_folders() {
    let spec = read(
        "app = x\nwalk shelf fs=fixtures/full-shelf :\nwalk both fs=log,empty-shelf net=server : n\nwalk none :\n",
    )
    .unwrap();
    let folders: Vec<(&str, &str)> = spec
        .walks
        .iter()
        .map(|walk| (walk.fs.as_str(), walk.net.as_str()))
        .collect();
    assert_eq!(
        folders,
        [
            ("fixtures/full-shelf", ""),
            ("log,empty-shelf", "server"),
            ("", "")
        ]
    );
}

#[test]
fn mistakes_say_where_they_are() {
    let problem = |body| read(body).unwrap_err();
    assert!(
        problem("app = x\nwalk one colour=red :\n").contains(":2: one: unknown options ['colour']")
    );
    assert!(problem("app = x\nwalk one skip=nope :\n").contains("unknown checks to skip ['nope']"));
    assert!(problem("app = x\nstandards = bar wings\n").contains("unknown standard 'wings'"));
    assert!(problem("walk one :\n").contains("no app = line"));
    assert!(problem("app = x\nwalk one : q\n").contains("unknown event q"));
    assert!(problem("app = x\nwalk one shelf=full :\n").contains("unknown options ['shelf']"));
    for (options, bad) in [
        ("fs=/tmp/x", "\"/tmp/x\""),
        ("fs=a,,b", "\"\""),
        ("fs=a net=/srv", "\"/srv\""),
    ] {
        assert!(
            read(&format!("app = x\nwalk one {options} :\n"))
                .unwrap_err()
                .contains(&format!(
                    "one: fs= and net= name folders beside the scenario file, not {bad}"
                )),
            "{options}"
        );
    }
    assert!(
        problem("app = x\nwalk one sizes=480 :\n").contains("a size is <width>x<height>, not 480")
    );
}

#[test]
fn checks_under_walks_and_coverage() {
    let spec = read(
        "app = x\ncoverage = full\nwalk root :\ncheck \"A\" is shown\ncheck toggle is state=on\n",
    )
    .unwrap();
    assert!(spec.full_coverage && spec.walks[0].checks.len() == 2);
    assert!(
        read("app = x\ncheck \"A\" is shown\n")
            .unwrap_err()
            .contains(":2: a check belongs under a walk")
    );
    assert!(
        read("app = x\ncoverage = most\n")
            .unwrap_err()
            .contains("coverage is full or report")
    );
    assert!(
        read("app = x\nwalk a :\ncheck \"A\" beside \"B\"\n")
            .unwrap_err()
            .contains(":3: check")
    );
}

#[test]
fn a_comment_after_a_setting_takes_two_spaces() {
    assert_eq!(read("app = a # b\n").unwrap().app, "a # b");
    assert_eq!(read("app = a  # b\n").unwrap().app, "a");
}

#[test]
fn every_setting_and_walk_option_listed_is_read_and_no_other() {
    use crate::testing::spec::lines::{SETTINGS, WALK_OPTIONS};
    let value = |key: &str| match key {
        "board" => "touch",
        "sizes" => "480x800",
        "standards" => "taps",
        "coverage" => "full",
        _ => "x",
    };
    for key in SETTINGS {
        let text = if key == "app" {
            "app = x\n".to_string()
        } else {
            format!("app = x\n{key} = {}\n", value(key))
        };
        assert!(read(&text).is_ok(), "{key}");
    }
    assert!(read("app = x\ncolour = blue\n").is_err());
    for option in WALK_OPTIONS {
        let word = match option {
            "covers" | "pushed" => option.to_string(),
            "skip" => "skip=fit".into(),
            "fs" | "net" => format!("{option}=fixtures"),
            _ => format!("{option}={}", value(option)),
        };
        assert!(
            read(&format!("app = x\nwalk one {word} : n\n")).is_ok(),
            "{option}"
        );
    }
    assert!(read("app = x\nwalk one colour=blue : n\n").is_err());
}
