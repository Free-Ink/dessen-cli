//! What a run of the screen tests is asked to do.

use serde::{Deserialize, Serialize};

/// The size with goldens when the settings name none (most boards are
/// 480x800), and the one whose goldens' names carry no size. Sizes without
/// goldens run every walk through the live checks and commit nothing.
pub const GOLDEN_SIZE: &str = "480x800";

#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "one field a command-line switch, each on or off by itself"
)]
pub struct Options {
    /// Paths in scenarios (manifests, fixtures) and build/ are under it.
    pub root: String,
    pub update: bool,
    pub show: bool,
    pub standards: bool,
    /// Report what the checks name of what each screen reports; compares nothing.
    pub coverage: bool,
    /// APP or APP/WALK.
    pub only: String,
    /// Empty: every size a walk names.
    pub sizes: Vec<String>,
    /// The sizes with goldens (`test.goldens`); the first names the screens
    /// of the sizes without.
    pub goldens: Vec<String>,
    /// Scenario files, each with the image it runs (empty: `<root>/build/<app>.bin`).
    pub files: Vec<(String, String)>,
    pub tolerance: i32,
    /// The runtime's version, which new goldens record.
    pub version: String,
    /// How many walks run at once, each in a copy of dsn; 1: one after
    /// another, in this process.
    pub jobs: usize,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            root: ".".into(),
            update: false,
            show: false,
            standards: false,
            coverage: false,
            only: String::new(),
            sizes: Vec::new(),
            goldens: vec![GOLDEN_SIZE.to_string()],
            files: Vec::new(),
            tolerance: 1,
            version: String::new(),
            jobs: 1,
        }
    }
}
