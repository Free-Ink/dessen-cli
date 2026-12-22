use std::path::Path;

use crate::testing::page::{escape, relative};

#[test]
fn links_from_the_build_folder() {
    let build = Path::new("/apps/tally/build");
    assert_eq!(
        relative(
            build,
            Path::new("/apps/tally/build/screens/tally/root@800x480.png")
        ),
        "screens/tally/root@800x480.png"
    );
    assert_eq!(
        relative(build, Path::new("/apps/tally/tests/golden/tally/root.png")),
        "../tests/golden/tally/root.png"
    );
}

#[test]
fn escapes_html() {
    assert_eq!(
        escape("<a href=\"x\">&</a>"),
        "&lt;a href=&quot;x&quot;&gt;&amp;&lt;/a&gt;"
    );
}

/// Each golden size shows its golden and what changed there; a picture an
/// earlier run left at a size that now has goldens is not shown twice.
#[test]
fn a_walk_shows_its_golden_at_each_size() {
    use crate::project::Project;
    use crate::testing::goldens::{Drawn, Goldens};
    use crate::testing::page::walk_section;

    let folder = std::env::temp_dir().join(format!("dsn-page-sizes-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("build/screens/demo")).unwrap();
    std::fs::create_dir_all(folder.join("build/screen-diffs/demo")).unwrap();
    std::fs::write(
        folder.join("Cargo.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    for picture in [
        "screens/demo/root@552x768.png",
        "screens/demo/root@800x480.png",
        "screen-diffs/demo/root@552x768.png",
    ] {
        std::fs::write(folder.join("build").join(picture), "").unwrap();
    }
    let golden_root = folder.join("tests/golden");
    let goldens: Vec<Goldens> = ["480x800", "552x768"]
        .iter()
        .map(|size| {
            let mut goldens = Goldens::open(&golden_root, "demo", size);
            goldens.record(
                "root",
                Drawn {
                    png: size.as_bytes().to_vec(),
                    ..Drawn::default()
                },
            );
            goldens.save(&["root".to_string()], false, "0.1.0").unwrap();
            Goldens::open(&golden_root, "demo", size)
        })
        .collect();
    let project = Project::find(&folder).unwrap();
    let section = walk_section(&project, "demo", "root", &goldens);
    let captions: Vec<&str> = section
        .split("<figcaption>")
        .skip(1)
        .filter_map(|part| part.split_once("</figcaption>").map(|(caption, _)| caption))
        .collect();
    assert_eq!(
        captions,
        [
            "golden, 480x800",
            "golden, 552x768",
            "what changed, 552x768",
            "800x480"
        ]
    );
    assert!(
        section.contains("../tests/golden/demo/root@552x768.png"),
        "{section}"
    );
    assert!(section.starts_with("<section class=\"changed\"><h3>root: changed</h3>"));
    let _ = std::fs::remove_dir_all(&folder);
}
