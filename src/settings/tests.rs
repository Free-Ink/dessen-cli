use crate::settings::Settings;

#[test]
fn sets_and_unsets_keys() {
    let here = std::env::current_dir().unwrap();
    let mut settings = Settings::default();
    settings.set("emulator", ".").unwrap();
    settings.set("firmware.X4Pro", ".").unwrap();
    settings.set("run.board", "x4pro").unwrap();
    assert_eq!(settings.emulator.as_deref(), Some(here.join(".").as_path()));
    assert_eq!(
        settings
            .entries()
            .iter()
            .map(|(key, _)| key.as_str())
            .collect::<Vec<_>>(),
        ["emulator", "firmware.x4pro", "run.board"]
    );
    settings.unset("firmware.x4pro").unwrap();
    assert!(settings.firmware.is_empty());
    assert!(settings.unset("firmware.x4pro").is_err());
}

#[test]
fn keeps_a_boards_firmware_absolute() {
    let here = std::env::current_dir().unwrap();
    let mut settings = Settings::default();
    settings
        .set_firmware("X4Pro", std::path::Path::new("."))
        .unwrap();
    assert_eq!(settings.firmware["x4pro"], here.join("."));
    let missing = settings
        .set_firmware("x3", std::path::Path::new("/no/such/build"))
        .unwrap_err();
    assert_eq!(missing.to_string(), "/no/such/build does not exist");
    let board = settings
        .set_firmware("kindle", std::path::Path::new("."))
        .unwrap_err();
    assert!(board.to_string().starts_with("kindle is not a board"));
    assert_eq!(settings.firmware.len(), 1);
}

#[test]
fn refuses_what_it_does_not_know() {
    let mut settings = Settings::default();
    let unknown = settings.set("colour", "blue").unwrap_err();
    assert!(unknown.to_string().starts_with("dsn has no setting colour"));
    let board = settings.set("run.board", "kindle").unwrap_err();
    assert!(board.to_string().starts_with("kindle is not a board"));
    let missing = settings.set("emulator", "/no/such/dessen").unwrap_err();
    assert_eq!(missing.to_string(), "/no/such/dessen does not exist");
}

#[test]
fn wifi_is_a_switch_an_app_can_turn_off() {
    let mut global = Settings::default();
    global.set("run.wifi", "on").unwrap();
    let mut app = Settings::default();
    app.set("run.wifi", "False").unwrap();
    assert_eq!(
        app.entries(),
        [("run.wifi".to_string(), "false".to_string())]
    );
    let wrong = app.set("run.wifi", "maybe").unwrap_err();
    assert_eq!(wrong.to_string(), "maybe is not on or off: true or false");
    let mut merged = global.clone();
    merged.overlay(&app);
    assert_eq!(merged.run.wifi, Some(false));
    merged.overlay(&Settings::default());
    assert_eq!(merged.run.wifi, Some(false));
    let text = toml::to_string(&app).unwrap();
    assert_eq!(text, "[run]\nwifi = false\n");
    app.unset("run.wifi").unwrap();
    assert_eq!(app.entries(), []);
}

#[test]
fn install_keeps_a_card_that_need_not_be_mounted() {
    let mut app = Settings::default();
    app.set("install.to", "/Volumes/NOT-MOUNTED-HERE").unwrap();
    app.set("install.home", "yes").unwrap();
    app.set("install.eject", "off").unwrap();
    assert_eq!(
        app.entries(),
        [
            (
                "install.to".to_string(),
                "/Volumes/NOT-MOUNTED-HERE".to_string()
            ),
            ("install.home".to_string(), "true".to_string()),
            ("install.eject".to_string(), "false".to_string()),
        ]
    );
    let text = toml::to_string(&app).unwrap();
    assert_eq!(
        text,
        "[install]\nto = \"/Volumes/NOT-MOUNTED-HERE\"\nhome = true\neject = false\n"
    );
    assert_eq!(toml::from_str::<Settings>(&text).unwrap(), app);
    let mut merged = Settings::default();
    merged.set("install.eject", "on").unwrap();
    merged.overlay(&app);
    assert_eq!(merged.install.eject, Some(false));
    app.unset("install.to").unwrap();
    assert!(app.unset("install.to").is_err());
}

#[test]
fn golden_sizes_are_480x800_until_the_test_table_names_others() {
    assert_eq!(
        Settings::default().test.golden_sizes().unwrap(),
        ["480x800"]
    );
    let read: Settings = toml::from_str("[test]\ngoldens = [\"480x800\", \"552x768\"]\n").unwrap();
    assert_eq!(read.test.golden_sizes().unwrap(), ["480x800", "552x768"]);
    assert_eq!(
        read.entries(),
        [("test.goldens".to_string(), "480x800,552x768".to_string())]
    );
    assert!(toml::from_str::<Settings>("[test]\ngolden = [\"480x800\"]\n").is_err());
    let wrong: Settings = toml::from_str("[test]\ngoldens = [\"552by768\"]\n").unwrap();
    let error = wrong.test.golden_sizes().unwrap_err().to_string();
    assert!(
        error.starts_with("\"552by768\" is not a screen size"),
        "{error}"
    );
    let none: Settings = toml::from_str("[test]\ngoldens = []\n").unwrap();
    assert!(none.test.golden_sizes().is_err());
}

#[test]
fn dsn_config_sets_the_golden_sizes() {
    let mut app = Settings::default();
    app.set("test.goldens", "480x800, 552x768").unwrap();
    assert_eq!(
        app.test.goldens.as_deref(),
        Some(&["480x800".to_string(), "552x768".to_string()][..])
    );
    let text = toml::to_string(&app).unwrap();
    assert_eq!(text, "[test]\ngoldens = [\"480x800\", \"552x768\"]\n");
    assert_eq!(toml::from_str::<Settings>(&text).unwrap(), app);
    let twice = app.set("test.goldens", "552x768,552x768").unwrap_err();
    assert_eq!(
        twice.to_string(),
        "552x768 is named twice among the golden sizes"
    );
    assert!(app.set("test.goldens", "").is_err());
    assert!(app.set("test.goldens", "480x800,wide").is_err());
    assert_eq!(app.test.golden_sizes().unwrap(), ["480x800", "552x768"]);
    let mut merged = Settings::default();
    merged.set("test.goldens", "800x480").unwrap();
    merged.overlay(&app);
    assert_eq!(merged.test.golden_sizes().unwrap(), ["480x800", "552x768"]);
    app.unset("test.goldens").unwrap();
    assert!(app.unset("test.goldens").is_err());
    assert_eq!(toml::to_string(&app).unwrap(), "");
}

#[test]
fn reads_back_what_it_writes() {
    let mut settings = Settings::default();
    settings.set("emulator", ".").unwrap();
    settings.set("run.board", "x3").unwrap();
    let text = toml::to_string(&settings).unwrap();
    assert_eq!(toml::from_str::<Settings>(&text).unwrap(), settings);
    assert!(toml::from_str::<Settings>("colour = 1").is_err());
}

mod files {
    use std::fs;
    use std::path::{Path, PathBuf};

    use crate::settings::files::{Layers, lexical, project_path, relative};

    /// A folder of its own for one test, emptied first.
    fn scratch(name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("dsn-settings-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("makes the scratch folder");
        folder
    }

    #[test]
    fn paths_are_taken_as_written() {
        assert_eq!(
            lexical(Path::new("/apps/opds/./../tally")),
            Path::new("/apps/tally")
        );
        assert_eq!(lexical(Path::new("/..")), Path::new("/"));
        let app = Path::new("/home/ann/apps/tally");
        assert_eq!(
            relative(Path::new("/home/ann/builds/x4pro"), app),
            Path::new("../../builds/x4pro")
        );
        assert_eq!(
            relative(Path::new("/home/ann/apps/tally/card.img"), app),
            Path::new("card.img")
        );
        assert_eq!(relative(app, app), Path::new("."));
        // Nothing shared but the root: the path says more than ../../../..
        assert_eq!(
            relative(Path::new("/Applications/eink-qemu.app"), app),
            Path::new("/Applications/eink-qemu.app")
        );
    }

    #[test]
    fn an_app_has_one_settings_file_under_either_name() {
        let app = scratch("names");
        assert_eq!(project_path(&app).unwrap(), app.join("dsn.toml"));
        fs::write(app.join(".dsn.toml"), "").unwrap();
        assert_eq!(project_path(&app).unwrap(), app.join(".dsn.toml"));
        fs::write(app.join("dsn.toml"), "").unwrap();
        let both = project_path(&app).unwrap_err().to_string();
        assert!(
            both.ends_with("has both dsn.toml and .dsn.toml: keep one"),
            "{both}"
        );
    }

    #[test]
    fn the_apps_file_comes_first_key_by_key() {
        let home = scratch("layers");
        let app = home.join("apps/tally");
        let builds = home.join("builds");
        for folder in [&app, &builds.join("x3"), &builds.join("x4pro")] {
            fs::create_dir_all(folder).unwrap();
        }
        let global = home.join("config.toml");
        fs::write(
            &global,
            format!(
                "run.board = \"x3\"\n[firmware]\nx3 = \"{}\"\nx4pro = \"/old/x4pro\"\n",
                builds.join("x3").display()
            ),
        )
        .unwrap();
        fs::write(
            app.join(".dsn.toml"),
            "[firmware]\nx4pro = \"../../builds/x4pro\"\n",
        )
        .unwrap();
        let layers = Layers::load_at(Some(&app), global.clone()).unwrap();
        let merged = layers.merged();
        assert_eq!(merged.firmware["x4pro"], builds.join("x4pro"));
        assert_eq!(merged.firmware["x3"], builds.join("x3"));
        assert_eq!(merged.run.board.as_deref(), Some("x3"));
        assert_eq!(layers.source("firmware.x4pro"), app.join(".dsn.toml"));
        assert_eq!(layers.source("firmware.x3"), global);
    }

    /// `dsn test` with scenario files named reads the folder's dsn.toml,
    /// app or not (a repository of several apps), before the global file.
    #[test]
    fn the_golden_sizes_come_from_the_folders_file() {
        let home = scratch("goldens");
        let repository = home.join("apps");
        fs::create_dir_all(&repository).unwrap();
        let global = home.join("config.toml");
        fs::write(&global, "[test]\ngoldens = [\"800x480\"]\n").unwrap();
        let layers = Layers::load_at(Some(&repository), global.clone()).unwrap();
        assert_eq!(layers.merged().test.golden_sizes().unwrap(), ["800x480"]);
        fs::write(
            repository.join("dsn.toml"),
            "[test]\ngoldens = [\"480x800\", \"552x768\"]\n",
        )
        .unwrap();
        let layers = Layers::load_at(Some(&repository), global).unwrap();
        assert_eq!(
            layers.merged().test.golden_sizes().unwrap(),
            ["480x800", "552x768"]
        );
        assert_eq!(layers.source("test.goldens"), repository.join("dsn.toml"));
    }

    #[test]
    fn a_change_in_an_app_is_written_relative_to_it() {
        let home = scratch("writes");
        let app = home.join("apps/tally");
        let card = home.join("cards/blank.img");
        fs::create_dir_all(&app).unwrap();
        fs::create_dir_all(card.parent().unwrap()).unwrap();
        fs::write(&card, "").unwrap();
        let global = home.join("config.toml");
        let mut layers = Layers::load_at(Some(&app), global.clone()).unwrap();
        let layer = layers.target(false);
        layer
            .settings
            .set("run.card", &card.to_string_lossy())
            .unwrap();
        layer.save().unwrap();
        let written = fs::read_to_string(app.join("dsn.toml")).unwrap();
        assert!(
            written.contains("card = \"../../cards/blank.img\""),
            "{written}"
        );
        assert!(!global.exists(), "the global file is left alone");
        let again = Layers::load_at(Some(&app), global.clone()).unwrap();
        assert_eq!(again.merged().run.card, Some(card));
        let mut layers = again;
        let layer = layers.target(true);
        layer.settings.set("run.board", "picco").unwrap();
        layer.save().unwrap();
        assert!(
            fs::read_to_string(&global)
                .unwrap()
                .contains("board = \"picco\"")
        );
    }
}
