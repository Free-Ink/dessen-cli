use std::path::PathBuf;

use crate::emulator::card::Card;
use crate::emulator::web::staging::{files_in, firmware_file, write_card};
use crate::emulator::{Board, Launch};

fn scratch(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("dsn-web-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

#[test]
fn a_build_folder_gives_its_firmware_bin() {
    let folder = scratch("firmware");
    assert!(firmware_file(&folder).is_err());
    std::fs::write(folder.join("firmware.bin"), b"app").unwrap();
    assert_eq!(firmware_file(&folder).unwrap(), folder.join("firmware.bin"));
    let named = folder.join("crosspoint-x3.bin");
    std::fs::write(&named, b"app").unwrap();
    assert_eq!(firmware_file(&named).unwrap(), named);
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn the_card_holds_the_plugin_folder_and_opens_the_app() {
    let folder = scratch("card");
    let plugin = folder.join("plugin");
    std::fs::create_dir_all(plugin.join("art")).unwrap();
    std::fs::write(plugin.join("app.bin"), b"image").unwrap();
    std::fs::write(plugin.join("manifest.json"), b"{}").unwrap();
    std::fs::write(plugin.join("art/tiles.bin"), b"tiles").unwrap();
    let names: Vec<String> = files_in(&plugin)
        .unwrap()
        .into_iter()
        .map(|(_, name)| name)
        .collect();
    assert_eq!(names, ["app.bin", "art/tiles.bin", "manifest.json"]);

    let launch = Launch {
        firmware: PathBuf::from("firmware.bin"),
        board: Board::X3,
        card: None,
        home: Some("word-game".to_string()),
        window: true,
        turbo: false,
        wifi: false,
        steps: Vec::new(),
    };
    let image = folder.join("card.img");
    let plugins = [(plugin.clone(), "word-game".to_string())];
    write_card(&plugins, &launch, &image).unwrap();
    let card = Card::from_image(&image).unwrap();
    let read = |path: &str| card.read(path).unwrap().unwrap();
    assert_eq!(read("/plugins/word-game/app.bin"), b"image");
    assert_eq!(read("/plugins/word-game/art/tiles.bin"), b"tiles");
    let settings = String::from_utf8(read("/.crosspoint/settings.json")).unwrap();
    assert!(settings.contains("\"customHomeApp\":\"/plugins/word-game/app.bin\""));
    assert!(card.read("/.crosspoint/wifi.json").unwrap().is_none());

    let only_put = Launch {
        home: None,
        wifi: true,
        ..launch
    };
    write_card(&plugins, &only_put, &image).unwrap();
    let card = Card::from_image(&image).unwrap();
    assert!(card.read("/.crosspoint/settings.json").unwrap().is_none());
    let wifi = String::from_utf8(card.read("/.crosspoint/wifi.json").unwrap().unwrap()).unwrap();
    assert!(wifi.contains("\"lastConnectedSsid\":\"PICSimLabWifi\""));
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn every_app_already_built_goes_on_the_card() {
    let folder = scratch("several");
    let plugins: Vec<(PathBuf, String)> = ["dice_zig", "hello_xpui"]
        .iter()
        .map(|name| {
            let plugin = folder.join("sd/plugins").join(name);
            std::fs::create_dir_all(&plugin).unwrap();
            std::fs::write(plugin.join("app.bin"), name.as_bytes()).unwrap();
            std::fs::write(plugin.join("manifest.json"), b"{}").unwrap();
            (plugin, (*name).to_string())
        })
        .collect();
    let launch = Launch {
        firmware: PathBuf::from("firmware.bin"),
        board: Board::X4,
        card: None,
        home: None,
        window: true,
        turbo: false,
        wifi: false,
        steps: Vec::new(),
    };
    let image = folder.join("card.img");
    write_card(&plugins, &launch, &image).unwrap();
    let card = Card::from_image(&image).unwrap();
    let read = |path: &str| card.read(path).unwrap().unwrap();
    assert_eq!(read("/plugins/dice_zig/app.bin"), b"dice_zig");
    assert_eq!(read("/plugins/hello_xpui/app.bin"), b"hello_xpui");
    assert_eq!(read("/plugins/hello_xpui/manifest.json"), b"{}");
    assert!(card.read("/.crosspoint/settings.json").unwrap().is_none());
    std::fs::remove_dir_all(&folder).unwrap();
}
