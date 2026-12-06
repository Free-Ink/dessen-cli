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
