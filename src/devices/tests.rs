use clap::ValueEnum;

use crate::devices::{Device, FILE, check_own, check_screen, listed, listed_by_id, parse};
use crate::emulator::Board;
use crate::flash::image::Chip;

/// One entry as `devices.toml` writes it, with `change` applied to its lines.
fn entry(change: impl Fn(&str) -> Option<String>) -> String {
    let lines = [
        "id = \"acme6\"",
        "brand = \"Acme\"",
        "name = \"Reader 6\"",
        "screen = \"600x960\"",
        "chip = \"ESP32-S3\"",
        "buttons = true",
        "touch = true",
        "psram = true",
    ];
    let kept: Vec<String> = lines.iter().filter_map(|line| change(line)).collect();
    format!("[[devices]]\n{}\n", kept.join("\n"))
}

/// The entry as it is.
fn whole() -> String {
    entry(|line| Some(line.to_string()))
}

#[test]
fn the_file_dsn_carries_is_read() {
    assert!(parse(FILE).is_ok());
    assert!(listed().len() >= Board::value_variants().len());
    assert!(parse(&whole()).is_ok(), "the sample entry is good");
}

/// `dsn run` and `dsn flash` keep their boards in code: each is in the
/// file, by its name, with the chip `dsn flash` checks a firmware against.
#[test]
fn every_board_dsn_runs_or_flashes_is_in_the_file() {
    for board in Board::value_variants() {
        let device = listed_by_id(board.name())
            .unwrap_or_else(|| panic!("{} is not in devices.toml", board.name()));
        assert_eq!(device.chip, Chip::of(*board).name(), "{}", board.name());
        assert_eq!(device.has(), board.has(), "{}", board.name());
    }
}

#[test]
fn a_bad_entry_is_refused() {
    let without = |field: &'static str| {
        entry(move |line: &str| (!line.starts_with(field)).then(|| line.to_string()))
    };
    let with = |field: &'static str, value: &'static str| {
        entry(move |line: &str| {
            Some(if line.starts_with(field) {
                format!("{field} = {value}")
            } else {
                line.to_string()
            })
        })
    };
    let bad = [
        ("no brand", without("brand")),
        ("no name", without("name")),
        ("no screen", without("screen")),
        ("no buttons", without("buttons")),
        ("no touch", without("touch")),
        ("no psram", without("psram")),
        ("no id", without("id")),
        ("no chip", without("chip")),
        ("an id with capitals", with("id", "\"Acme6\"")),
        ("an empty brand", with("brand", "\" \"")),
        ("a size that is no size", with("screen", "\"600 by 960\"")),
        ("a size in landscape", with("screen", "\"960x600\"")),
        ("a size with a sign", with("screen", "\"+600x960\"")),
        ("a size of zero", with("screen", "\"0x960\"")),
        (
            "a field dsn does not know",
            format!("{}stylus = true\n", whole()),
        ),
    ];
    for (what, text) in &bad {
        assert!(parse(text).is_err(), "{what} is taken:\n{text}");
    }
    let unusable = entry(|line: &str| {
        Some(match line {
            "buttons = true" => "buttons = false".into(),
            "touch = true" => "touch = false".into(),
            other => other.to_string(),
        })
    });
    assert!(parse(&unusable).is_err(), "neither buttons nor touch");
    let twice = format!("{}{}", whole(), whole());
    assert!(parse(&twice).is_err(), "the same id twice");
    let renamed = entry(|line: &str| {
        Some(if line.starts_with("id") {
            "id = \"acme6b\"".into()
        } else {
            line.to_string()
        })
    });
    assert!(
        parse(&format!("{}{renamed}", whole())).is_err(),
        "the same brand and name twice"
    );
    let earlier = entry(|line: &str| {
        Some(match line {
            "id = \"acme6\"" => "id = \"acme1\"".into(),
            "name = \"Reader 6\"" => "name = \"Reader 1\"".into(),
            other => other.to_string(),
        })
    });
    assert!(parse(&format!("{earlier}{}", whole())).is_ok());
    assert!(
        parse(&format!("{}{earlier}", whole())).is_err(),
        "out of order"
    );
}

#[test]
fn a_screen_is_portrait_and_written_plain() {
    assert!(check_screen("600x960").is_ok());
    assert!(check_screen("600x600").is_ok());
    let landscape = check_screen("960x600").unwrap_err().to_string();
    assert!(landscape.contains("(600x960)"), "{landscape}");
    assert!(check_screen("600x").is_err());
    assert!(check_screen("0600x960").is_err());
}

/// A device of the user's own, as `dsn new` saves one.
fn own() -> Device {
    Device {
        id: String::new(),
        brand: "Acme".into(),
        name: "Reader 6".into(),
        screen: "600x960".into(),
        chip: String::new(),
        buttons: false,
        touch: true,
        psram: true,
    }
}

#[test]
fn the_users_own_devices_are_checked_too() {
    assert!(check_own(&[own()]).is_ok());
    assert!(own().is_own());
    assert_eq!(own().label(), "Acme Reader 6 (600x960, your own)");
    assert_eq!(listed_by_id("x3").unwrap().label(), "Xteink X3 (528x792)");
    assert!(check_own(&[own(), own()]).is_err(), "twice");
    let with_id = Device {
        id: "acme6".into(),
        ..own()
    };
    assert!(check_own(&[with_id]).is_err(), "an id is for dsn's own");
    let known = Device {
        brand: "xteink".into(),
        name: "x4".into(),
        ..own()
    };
    assert!(check_own(&[known]).is_err(), "one dsn knows");
    let landscape = Device {
        screen: "960x600".into(),
        ..own()
    };
    assert!(check_own(&[landscape]).is_err());
}

/// Every field of an entry is in docs/configuration.md's table of the
/// file, and the table names no other.
#[test]
fn the_docs_describe_every_field() {
    let docs = include_str!("../../docs/configuration.md");
    let section = docs
        .split("\n## ")
        .find(|part| part.starts_with("devices.toml"))
        .expect("docs/configuration.md has a section on devices.toml");
    let described: Vec<&str> = section
        .lines()
        .filter_map(|line| line.strip_prefix("| `"))
        .filter_map(|rest| rest.split('`').next())
        .collect();
    let sample: toml::Table = toml::from_str(&whole()).unwrap();
    let entry = &sample["devices"].as_array().unwrap()[0];
    let fields: Vec<&str> = entry
        .as_table()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    let mut sorted = described.clone();
    sorted.sort_unstable();
    let mut expected = fields.clone();
    expected.sort_unstable();
    assert_eq!(sorted, expected, "the docs' fields are the entry's");
    let written: toml::Table =
        toml::from_str(&toml::to_string(&listed_by_id("x4").unwrap()).unwrap()).unwrap();
    assert_eq!(written.len(), fields.len(), "the sample has every field");
}

#[test]
fn a_device_is_named_by_its_id_or_its_brand_and_name() {
    assert_eq!(listed_by_id("eego_a4").unwrap().key(), "eego_a4");
    assert_eq!(own().key(), "acme_reader_6");
    let spaced = Device {
        brand: "  Acme ".into(),
        name: "Reader-6 (Plus)".into(),
        ..own()
    };
    assert_eq!(spaced.key(), "acme_reader_6_plus");
    let other_spelling = Device {
        name: "Reader-6".into(),
        ..own()
    };
    assert!(
        check_own(&[own(), other_spelling]).is_err(),
        "two named alike"
    );
    let an_id = Device {
        brand: "Xteink".into(),
        name: "X4 Pro".into(),
        ..own()
    };
    assert!(check_own(&[an_id]).is_err());
}
