use crate::settings::{EVERY_KEY, Settings};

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

#[test]
fn lists_every_key_not_set_with_its_default() {
    let every = Settings::default().unset_lines();
    assert_eq!(every.len(), EVERY_KEY.len());
    assert!(every[0].starts_with("# emulator  "));
    assert!(
        every
            .iter()
            .any(|line| line.starts_with("# run.wifi ") && line.ends_with("unset: true"))
    );
    let mut settings = Settings::default();
    settings.set("run.wifi", "off").unwrap();
    settings.set("firmware.x3", ".").unwrap();
    let some = settings.unset_lines();
    assert_eq!(some.len(), EVERY_KEY.len() - 1);
    assert!(!some.iter().any(|line| line.starts_with("# run.wifi ")));
    let firmware = some
        .iter()
        .find(|line| line.starts_with("# firmware.<board>"))
        .unwrap();
    assert!(firmware.contains("(none for x4, x4pro, picco, eego_a4, sticky)"));
}

/// The settings' JSON Schema, as an editor reads it.
fn schema() -> serde_json::Value {
    serde_json::from_str(include_str!("../../schemas/dsn.schema.json")).unwrap()
}

/// Every key the schema describes, as `dsn config set` names them, with its
/// description: a table's keys under its name, a board's firmware as
/// `firmware.<board>`.
fn schema_keys(properties: &serde_json::Value, prefix: &str, keys: &mut Vec<(String, String)>) {
    for (name, property) in properties.as_object().unwrap() {
        let key = format!("{prefix}{name}");
        if let Some(inner) = property.get("properties") {
            schema_keys(inner, &format!("{key}."), keys);
        } else {
            let key = if property.get("propertyNames").is_some() {
                format!("{key}.<board>")
            } else {
                key
            };
            let description = property["description"].as_str().unwrap().to_string();
            keys.push((key, description));
        }
    }
}

/// A value of the type the schema gives, as TOML.
fn sample(property: &serde_json::Value) -> String {
    if let Some(choices) = property.get("enum") {
        return format!("\"{}\"", choices[0].as_str().unwrap());
    }
    match property["type"].as_str().unwrap() {
        "string" => "\"somewhere\"".into(),
        "boolean" => "true".into(),
        "array" if property["items"]["type"] == "object" => {
            let fields: Vec<String> = property["items"]["properties"]
                .as_object()
                .unwrap()
                .iter()
                .map(|(key, value)| match value["type"].as_str().unwrap() {
                    "boolean" => format!("{key} = true"),
                    _ => format!("{key} = \"{}\"", value["examples"][0].as_str().unwrap()),
                })
                .collect();
            format!("[{{ {} }}]", fields.join(", "))
        }
        "array" => "[\"480x800\"]".into(),
        "object" => format!(
            "{{ {} = \"somewhere\" }}",
            property["propertyNames"]["enum"][0]
        ),
        other => panic!("no sample of a {other}"),
    }
}

/// Settings with every key set, written so a new field fails to compile here.
fn every_setting() -> Settings {
    use std::collections::BTreeMap;
    use std::path::PathBuf;
    Settings {
        emulator: Some(PathBuf::from("eink-qemu")),
        firmware: BTreeMap::from([("x4".to_string(), PathBuf::from("build"))]),
        run: crate::settings::RunSettings {
            board: Some("x4".into()),
            card: Some(PathBuf::from("card.img")),
            wifi: Some(false),
        },
        install: crate::settings::InstallSettings {
            to: Some(PathBuf::from("/Volumes/READER")),
            home: Some(true),
            eject: Some(false),
        },
        test: crate::settings::TestSettings {
            goldens: Some(vec!["480x800".into()]),
        },
        devices: vec![crate::devices::Device {
            id: String::new(),
            brand: "Acme".into(),
            name: "Reader 6".into(),
            screen: "600x960".into(),
            chip: String::new(),
            buttons: false,
            touch: true,
            psram: true,
        }],
    }
}

#[test]
fn the_schema_has_every_key_dsn_reads_and_no_other() {
    let mut keys = Vec::new();
    schema_keys(&schema()["properties"], "", &mut keys);
    let in_schema: Vec<&str> = keys.iter().map(|(key, _)| key.as_str()).collect();
    let listed: Vec<&str> = EVERY_KEY.iter().map(|key| key.name).collect();
    assert_eq!(
        in_schema, listed,
        "the schema's keys are EVERY_KEY's, in order"
    );
    let set: Vec<String> = every_setting()
        .entries()
        .into_iter()
        .map(|(key, _)| match key.strip_prefix("firmware.") {
            Some(_) => "firmware.<board>".to_string(),
            None => key,
        })
        .collect();
    assert_eq!(set, listed, "EVERY_KEY lists every field of Settings");
    for ((key, description), listed) in keys.iter().zip(&EVERY_KEY) {
        assert_eq!(
            description,
            &format!("{}. Unset: {}.", listed.what, listed.unset),
            "{key}: the schema says what dsn config show says"
        );
    }
}

#[test]
fn a_file_with_every_key_of_the_schema_is_read() {
    use std::fmt::Write as _;
    let schema = schema();
    let properties = schema["properties"].as_object().unwrap();
    let mut text = String::new();
    for (name, property) in properties {
        if property.get("properties").is_none() {
            writeln!(text, "{name} = {}", sample(property)).unwrap();
        }
    }
    for (name, property) in properties {
        if let Some(inner) = property.get("properties") {
            writeln!(text, "[{name}]").unwrap();
            for (key, value) in inner.as_object().unwrap() {
                writeln!(text, "{key} = {}", sample(value)).unwrap();
            }
        }
    }
    let read: Settings =
        toml::from_str(&text).unwrap_or_else(|problem| panic!("{problem}\n{text}"));
    assert_eq!(read.entries().len(), EVERY_KEY.len(), "{text}");
    // And back: what dsn writes has only keys the schema has.
    let written: toml::Table = toml::from_str(&toml::to_string(&every_setting()).unwrap()).unwrap();
    for (name, value) in &written {
        let property = &properties[name.as_str()];
        let inner = property
            .get("properties")
            .or_else(|| property["items"].get("properties"));
        let tables: Vec<&toml::Table> = match value {
            toml::Value::Table(table) => vec![table],
            toml::Value::Array(items) => items.iter().filter_map(toml::Value::as_table).collect(),
            _ => Vec::new(),
        };
        // A board's firmware is a table of any board's name.
        let Some(inner) = inner else { continue };
        for table in tables {
            for key in table.keys() {
                assert!(
                    inner.get(key).is_some(),
                    "{name}.{key} is not in the schema"
                );
            }
        }
    }
}

#[test]
fn the_schema_names_the_boards_dsn_knows() {
    use clap::ValueEnum;
    let boards: Vec<&str> = crate::emulator::Board::value_variants()
        .iter()
        .map(|board| board.name())
        .collect();
    let schema = schema();
    let names = |value: &serde_json::Value| -> Vec<String> {
        value
            .as_array()
            .unwrap()
            .iter()
            .map(|name| name.as_str().unwrap().to_string())
            .collect()
    };
    let properties = &schema["properties"];
    assert_eq!(
        names(&properties["firmware"]["propertyNames"]["enum"]),
        boards
    );
    assert_eq!(
        names(&properties["run"]["properties"]["board"]["enum"]),
        boards
    );
    assert_eq!(schema["$id"], crate::settings::SCHEMA);
}

#[test]
fn every_key_is_set_and_unset_by_its_name() {
    for key in EVERY_KEY.iter().filter(|key| key.name != "devices") {
        let name = key.name.replace("<board>", "x4");
        let value = match name.as_str() {
            "run.board" => "x4",
            "run.wifi" | "install.home" | "install.eject" => "on",
            "test.goldens" => "480x800",
            _ => ".",
        };
        let mut settings = Settings::default();
        settings
            .set(&name, value)
            .unwrap_or_else(|problem| panic!("{name}: {problem}"));
        assert!(settings.has(&name), "{name}");
        settings.unset(&name).unwrap();
        assert!(!settings.has(&name), "{name}");
    }
}

#[test]
fn a_settings_file_keeps_its_schema_line() {
    let root = std::env::temp_dir().join(format!("dsn-schema-line-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let global = root.join("config.toml");
    let mut layers = crate::settings::files::Layers::load_at(None, global.clone()).unwrap();
    layers.target(true).settings.set("run.wifi", "off").unwrap();
    layers.target(true).save().unwrap();
    let written = std::fs::read_to_string(&global).unwrap();
    assert!(
        written.starts_with(&format!("#:schema {}\n", crate::settings::SCHEMA)),
        "a new file names the schema: {written}"
    );
    std::fs::write(&global, "#:schema ./mine.json\n[run]\nwifi = false\n").unwrap();
    let mut layers = crate::settings::files::Layers::load_at(None, global.clone()).unwrap();
    layers
        .target(true)
        .settings
        .set("install.home", "on")
        .unwrap();
    layers.target(true).save().unwrap();
    let written = std::fs::read_to_string(&global).unwrap();
    assert!(written.starts_with("#:schema ./mine.json\n"), "{written}");
    assert!(written.contains("home = true"), "{written}");
    std::fs::remove_dir_all(&root).unwrap();
}

/// `[[devices]]` is the global file's alone, and `dsn config` changes no
/// device: `dsn new` adds one, the file is where to remove one.
#[test]
fn devices_are_listed_not_set() {
    let mut settings = every_setting();
    for change in [settings.set("devices", "x"), settings.unset("devices")] {
        let problem = change.unwrap_err().to_string();
        assert!(problem.contains("dsn new adds one"), "{problem}");
    }
    let shown: Vec<(String, String)> = settings
        .entries()
        .into_iter()
        .filter(|(key, _)| key == "devices")
        .collect();
    assert_eq!(
        shown,
        [(
            "devices".to_string(),
            "acme_reader_6: Acme Reader 6, 600x960, touch, PSRAM".to_string()
        )]
    );
    assert!(
        !settings
            .unset_lines()
            .iter()
            .any(|line| line.starts_with("# devices "))
    );
    let root = std::env::temp_dir().join(format!("dsn-devices-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let global = root.join("config.toml");
    let mut layers = crate::settings::files::Layers::load_at(None, global.clone()).unwrap();
    layers
        .target(true)
        .settings
        .devices
        .clone_from(&settings.devices);
    layers.target(true).save().unwrap();
    let written = std::fs::read_to_string(&global).unwrap();
    assert!(
        written.contains("[[devices]]\nbrand = \"Acme\""),
        "{written}"
    );
    let again = crate::settings::files::Layers::load_at(None, global.clone()).unwrap();
    assert_eq!(again.global.settings.devices, settings.devices);
    let app = root.join("app");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(app.join("dsn.toml"), &written).unwrap();
    let refused = crate::settings::files::Layers::load_at(Some(&app), global.clone());
    assert!(refused.is_err(), "an app's file keeps no devices");
    std::fs::write(&global, written.replace("600x960", "960x600")).unwrap();
    assert!(crate::settings::files::Layers::load_at(None, global).is_err());
    std::fs::remove_dir_all(&root).unwrap();
}
