use std::fs;
use std::path::{Path, PathBuf};

use crate::findings::{Findings, Level};
use crate::project::manifest::icon::{Icon, read};
use crate::project::manifest::rules::KEYS;
use crate::project::manifest::rules::{check, lower_case_word};
use crate::project::manifest::store::{is_email, is_id, is_person, is_version, is_website};
use crate::project::manifest::{Manifest, icon_of};
use crate::project::manifest::{REQUIREMENTS, SCHEMA, SCHEMA_KEY, for_card};

/// A new, empty folder for one test's files.
fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("dsn-manifest-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("a folder");
    folder
}

fn levels_in(folder: &Path, text: &str) -> Vec<(Level, String)> {
    let mut findings = Findings::default();
    check("app.json", text, folder, &mut findings);
    findings
        .list
        .into_iter()
        .map(|finding| (finding.level, finding.message))
        .collect()
}

fn levels(text: &str) -> Vec<(Level, String)> {
    levels_in(Path::new("/nowhere"), text)
}

fn messages(text: &str) -> Vec<String> {
    levels(text)
        .into_iter()
        .map(|(_, message)| message)
        .collect()
}

/// A PNG of `width`×`height` pixels of `color`'s samples, each pixel `pixel(index)`.
fn png(
    width: u32,
    height: u32,
    color: png::ColorType,
    pixel: impl Fn(usize) -> Vec<u8>,
) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, width, height);
    encoder.set_color(color);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().expect("a header");
    let count = usize::try_from(width * height).expect("small");
    let data: Vec<u8> = (0..count).flat_map(&pixel).collect();
    writer.write_image_data(&data).expect("pixels");
    drop(writer);
    out
}

/// A 64×64 icon in black and white.
fn black_and_white() -> Vec<u8> {
    png(64, 64, png::ColorType::Grayscale, |index| {
        vec![if index % 3 == 0 { 0 } else { 255 }]
    })
}

#[test]
fn a_plain_manifest_is_good() {
    let found = levels(r#"{ "title": "Tally", "description": "Counts taps" }"#);
    assert_eq!(
        found,
        [(Level::Good, "app.json: title \"Tally\"".to_string())]
    );
}

#[test]
fn names_what_is_wrong() {
    let found = levels(r#"{ "title": "next shelf", "requires": ["touch", "wifi"], "colour": 1 }"#);
    let messages: Vec<&str> = found.iter().map(|(_, message)| message.as_str()).collect();
    assert_eq!(
        messages,
        [
            "app.json: \"next shelf\" is not in Title Case (\"next\")",
            "app.json has no description",
            "app.json: \"requires\" names \"wifi\"",
            "app.json: \"colour\" is not a manifest key",
        ]
    );
    assert_eq!(found[2].0, Level::Error);
}

#[test]
fn title_case_leaves_minor_words_alone() {
    assert_eq!(lower_case_word("Lights of the Shelf"), None);
    assert_eq!(lower_case_word("the Shelf"), Some("the"));
}

#[test]
fn broken_json_is_an_error() {
    let found = levels("{ \"title\": ");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].0, Level::Error);
}

#[test]
fn writes_only_the_keys_that_say_something() {
    let manifest = Manifest {
        title: "Tally".into(),
        description: "Counts taps".into(),
        ..Manifest::default()
    };
    assert_eq!(
        manifest.to_json(),
        "{\n  \"title\": \"Tally\",\n  \"description\": \"Counts taps\"\n}\n"
    );
    let launcher = Manifest {
        requires: vec!["touch".into()],
        home: true,
        ..manifest
    };
    assert!(
        launcher
            .to_json()
            .contains("\"requires\": [\n    \"touch\"\n  ],\n  \"home\": true")
    );
}

#[test]
fn a_manifest_a_store_can_list_is_good() {
    let found = levels(
        r#"{
          "title": "Tally", "description": "Counts taps",
          "id": "org.example.tally", "version": "1.2.0-beta.1", "website": "https://example.org/tally",
          "authors": ["Ana Lima <ana@example.org>", "Bo Chen"],
          "contributors": ["Cy Diaz <cy@example.org>"]
        }"#,
    );
    assert_eq!(
        found,
        [(Level::Good, "app.json: title \"Tally\"".to_string())]
    );
}

#[test]
fn names_what_a_store_could_not_rely_on() {
    let found = messages(
        r#"{
          "title": "Tally", "description": "Counts taps",
          "id": "Tally", "version": "1.2", "website": "example.org",
          "authors": ["Ana Lima <ana>", ""], "contributors": [{ "name": "Bo" }],
          "author": "Ana Lima"
        }"#,
    );
    assert_eq!(
        found[1..],
        [
            "app.json: \"Tally\" is not a reverse-DNS identifier",
            "app.json: \"1.2\" is not a version",
            "app.json: \"example.org\" is not a web address",
            "app.json: \"authors\" has \"Ana Lima <ana>\"",
            "app.json: \"authors\" has \"\"",
            "app.json: \"contributors\" has {\"name\":\"Bo\"}",
            "app.json: \"author\" is not a manifest key",
        ]
    );
    assert_eq!(
        messages(r#"{ "title": "Tally", "description": "Counts", "authors": "Bo" }"#)[1],
        "app.json: \"authors\" is not a list"
    );
    assert_eq!(
        messages(r#"{ "title": "Tally", "description": "Counts", "version": 1 }"#)[1],
        "app.json: \"version\" is not a string"
    );
    assert_eq!(
        messages(r#"{ "title": "Tally", "description": "Counts", "id": " " }"#)[1],
        "app.json: \"id\" is empty"
    );
}

#[test]
fn what_each_store_key_holds() {
    assert!(is_id("org.example.word-game"));
    assert!(is_id("io.github.someone.word_game2"));
    for wrong in [
        "tally",
        "org.Example.tally",
        "org..tally",
        "org.example.2048",
        ".org.tally",
    ] {
        assert!(!is_id(wrong), "{wrong}");
    }
    assert!(is_version("0.1.0"));
    assert!(is_version("10.20.30-rc.1"));
    for wrong in ["1.2", "1.2.3.4", "v1.2.3", "1.2.x", "1.2.3-", "1.2.3-a..b"] {
        assert!(!is_version(wrong), "{wrong}");
    }
    assert!(is_person("Ana Lima"));
    assert!(is_person("Ana Lima <ana@example.org>"));
    for wrong in [
        "",
        " ",
        "<ana@example.org>",
        "Ana <ana>",
        "Ana <ana@example.org",
        "Ana > Bo",
        "Ana <a@b.c> x",
    ] {
        assert!(!is_person(wrong), "{wrong}");
    }
    assert!(is_email("ana@example.org"));
    for wrong in [
        "ana",
        "@example.org",
        "ana@example",
        "ana@example.",
        "ana@example.org.",
        "a@b@c.d",
        "an a@b.c",
    ] {
        assert!(!is_email(wrong), "{wrong}");
    }
    assert!(is_website("https://example.org"));
    assert!(is_website("http://example.org/tally?x#y"));
    for wrong in [
        "example.org",
        "https://",
        "ftp://example.org",
        "https://exa mple.org",
    ] {
        assert!(!is_website(wrong), "{wrong}");
    }
}

#[test]
fn a_good_icon_is_beside_the_manifest() {
    let here = folder("icon-good");
    fs::write(here.join("icon.png"), black_and_white()).expect("written");
    let text = r#"{ "title": "Tally", "description": "Counts taps", "icon": "icon.png" }"#;
    assert_eq!(
        levels_in(&here, text),
        [
            (Level::Good, "app.json: title \"Tally\"".to_string()),
            (Level::Good, "app.json: icon icon.png".to_string()),
        ]
    );
    fs::write(here.join("app.json"), text).expect("written");
    assert_eq!(icon_of(&here.join("app.json")), Some(here.join("icon.png")));
}

#[test]
fn names_what_is_wrong_with_an_icon() {
    let here = folder("icon-wrong");
    let manifest = |icon: &str| {
        format!(r#"{{ "title": "Tally", "description": "Counts taps", "icon": "{icon}" }}"#)
    };
    let found = |icon: &str| -> Vec<String> {
        levels_in(&here, &manifest(icon))
            .into_iter()
            .skip(1)
            .map(|(_, message)| message)
            .collect()
    };
    assert_eq!(
        found("icon.png"),
        ["app.json: the icon, icon.png, is not beside it"]
    );
    assert_eq!(
        found("art/icon.png"),
        ["app.json: \"icon\" is not a PNG's file name"]
    );
    assert_eq!(
        found("icon.svg"),
        ["app.json: \"icon\" is not a PNG's file name"]
    );
    fs::write(here.join("app.json"), manifest("../secret.png")).expect("written");
    assert_eq!(
        icon_of(&here.join("app.json")),
        None,
        "never a path out of the folder"
    );

    fs::write(here.join("text.png"), "not a picture").expect("written");
    assert!(found("text.png")[0].starts_with("app.json: the icon, text.png, is not a PNG"));

    let coloured = png(32, 64, png::ColorType::Rgb, |index| {
        if index == 0 {
            vec![255, 255, 0]
        } else {
            vec![255; 3]
        }
    });
    fs::write(here.join("coloured.png"), coloured).expect("written");
    assert_eq!(
        found("coloured.png"),
        ["coloured.png is 32×64", "coloured.png has colour"]
    );

    let soft = png(64, 64, png::ColorType::GrayscaleAlpha, |index| {
        let grey = u8::try_from(index % 6 * 40).expect("small");
        vec![grey, if index == 5 { 0 } else { 255 }]
    });
    fs::write(here.join("soft.png"), soft).expect("written");
    let levels: Vec<Level> = levels_in(&here, &manifest("soft.png"))
        .into_iter()
        .skip(1)
        .map(|(level, _)| level)
        .collect();
    assert_eq!(
        found("soft.png"),
        [
            "soft.png has transparent pixels",
            "soft.png has 6 shades of grey"
        ]
    );
    assert_eq!(levels, [Level::Warning, Level::Warning]);
}

#[test]
fn reads_what_an_icon_holds() {
    assert_eq!(
        read(&black_and_white()),
        Ok(Icon {
            width: 64,
            height: 64,
            has_colour: false,
            has_transparency: false,
            shades: 2,
        })
    );
    let huge = png(2000, 1, png::ColorType::Grayscale, |_| vec![0]);
    assert_eq!(read(&huge).map(|icon| icon.width), Ok(2000));
}

#[test]
fn writes_the_store_keys_after_the_menu_entry() {
    let manifest = Manifest {
        title: "Tally".into(),
        description: "Counts taps".into(),
        id: Some("org.example.tally".into()),
        version: Some("0.1.0".into()),
        authors: vec!["Ana Lima <ana@example.org>".into()],
        contributors: vec!["Bo Chen".into()],
        requires: vec!["touch".into()],
        ..Manifest::default()
    };
    assert_eq!(
        manifest.to_json(),
        "{\n  \"title\": \"Tally\",\n  \"description\": \"Counts taps\",\n  \
         \"id\": \"org.example.tally\",\n  \"version\": \"0.1.0\",\n  \
         \"authors\": [\n    \"Ana Lima <ana@example.org>\"\n  ],\n  \
         \"contributors\": [\n    \"Bo Chen\"\n  ],\n  \
         \"requires\": [\n    \"touch\"\n  ]\n}\n"
    );
    let mut findings = Findings::default();
    check(
        "app.json",
        &manifest.to_json(),
        Path::new("/nowhere"),
        &mut findings,
    );
    assert!(
        !findings.has_errors(),
        "dsn check takes what dsn new writes"
    );
}

/// The manifest's JSON Schema, as an editor reads it.
fn schema() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../schemas/app.schema.json")).unwrap()
}

#[test]
fn the_schema_has_every_key_dsn_check_takes_and_no_other() {
    let schema = schema();
    let properties: Vec<&str> = schema["properties"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    let mut taken: Vec<&str> = KEYS.to_vec();
    taken.push(SCHEMA_KEY);
    let (mut sorted_properties, mut sorted_taken) = (properties.clone(), taken.clone());
    sorted_properties.sort_unstable();
    sorted_taken.sort_unstable();
    assert_eq!(sorted_properties, sorted_taken);
    let words: Vec<&str> = schema["properties"]["requires"]["items"]["enum"]
        .as_array()
        .unwrap()
        .iter()
        .map(|word| word.as_str().unwrap())
        .collect();
    assert_eq!(words, REQUIREMENTS);
    assert_eq!(schema["required"], serde_json::json!(["title"]));
    assert_eq!(schema["additionalProperties"], false);
    assert_eq!(schema["$id"], SCHEMA);
    // Every key dsn new can write is one the schema has.
    let written = Manifest {
        schema: Some(SCHEMA.into()),
        title: "Tally".into(),
        description: "Counts taps".into(),
        id: Some("org.example.tally".into()),
        version: Some("0.1.0".into()),
        website: Some("https://example.org".into()),
        authors: vec!["Ana Lima".into()],
        contributors: vec!["Bo Chen".into()],
        icon: Some("tally.png".into()),
        requires: vec!["touch".into()],
        home: true,
    };
    let written: serde_json::Value = serde_json::from_str(&written.to_json()).unwrap();
    let written: Vec<&str> = written
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        written, properties,
        "dsn new writes every key, in the schema's order"
    );
}

#[test]
fn the_schema_key_is_taken_and_left_off_the_card() {
    let text = format!(
        "{{\n  \"{SCHEMA_KEY}\": \"{SCHEMA}\",\n  \"title\": \"Tally\",\n  \
         \"description\": \"Counts taps\"\n}}\n"
    );
    assert!(levels(&text).iter().all(|(level, _)| *level == Level::Good));
    assert_eq!(
        for_card(&text).as_deref(),
        Some("{\n  \"title\": \"Tally\",\n  \"description\": \"Counts taps\"\n}\n")
    );
    assert_eq!(
        for_card("{ \"title\": \"Tally\" }"),
        None,
        "copied as it is"
    );
    let not_text = levels(&format!("{{ \"title\": \"Tally\", \"{SCHEMA_KEY}\": 3 }}"));
    assert!(
        not_text
            .iter()
            .any(|(level, message)| *level == Level::Warning && message.contains("$schema"))
    );
}
