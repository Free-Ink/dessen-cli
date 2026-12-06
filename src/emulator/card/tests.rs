use std::fs;
use std::path::PathBuf;

use crate::emulator::card::Card;
use crate::emulator::card::error::CardError;
use crate::emulator::card::home_app::SETTINGS_PATH;

/// A folder of its own for one test, emptied first.
fn scratch(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("card-proto-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("makes the scratch folder");
    folder
}

fn read_back(image: &std::path::Path, card_path: &str) -> Option<Vec<u8>> {
    Card::from_image(image)
        .expect("opens")
        .read(card_path)
        .expect("reads")
}

#[test]
fn reads_back_what_it_puts() {
    let folder = scratch("put");
    let host_file = folder.join("app.bin");
    fs::write(
        &host_file,
        (0..=255).cycle().take(5000).collect::<Vec<u8>>(),
    )
    .expect("writes");
    let mut card = Card::blank(40).expect("a FAT32 size");
    card.put(&host_file, "/plugins/hello/app.bin")
        .expect("puts");
    card.put_bytes(b"{}".to_vec(), "/plugins/hello/manifest.json")
        .expect("puts");
    let image = folder.join("card.img");
    card.write_to(&image).expect("writes the card");

    assert_eq!(
        read_back(&image, "/plugins/hello/app.bin"),
        fs::read(&host_file).ok()
    );
    assert_eq!(
        read_back(&image, "/plugins/hello/manifest.json"),
        Some(b"{}".to_vec())
    );
    assert_eq!(read_back(&image, "/plugins/other/app.bin"), None);
    assert_eq!(
        fs::metadata(&image).expect("exists").len(),
        40 * 1024 * 1024
    );
}

#[test]
fn writes_the_same_bytes_in_any_order() {
    let folder = scratch("order");
    let mut first = Card::blank(40).expect("a FAT32 size");
    first
        .put_bytes(b"a".to_vec(), "/plugins/a/app.bin")
        .expect("puts");
    first
        .put_bytes(b"b".to_vec(), "/plugins/b/app.bin")
        .expect("puts");
    let mut second = Card::blank(40).expect("a FAT32 size");
    second
        .put_bytes(b"b".to_vec(), "/plugins/b/app.bin")
        .expect("puts");
    second
        .put_bytes(b"a".to_vec(), "/plugins/a/app.bin")
        .expect("puts");
    first.write_to(&folder.join("first.img")).expect("writes");
    second.write_to(&folder.join("second.img")).expect("writes");
    let first_bytes = fs::read(folder.join("first.img")).expect("reads");
    let second_bytes = fs::read(folder.join("second.img")).expect("reads");
    assert!(first_bytes == second_bytes, "the two cards differ");
}

#[test]
fn keeps_the_files_of_the_image_it_starts_from() {
    let folder = scratch("image");
    let mut original = Card::blank(40).expect("a FAT32 size");
    original
        .put_bytes(b"book".to_vec(), "/book.epub")
        .expect("puts");
    original
        .put_bytes(br#"{"fontSize":14}"#.to_vec(), SETTINGS_PATH)
        .expect("puts");
    let source = folder.join("source.img");
    original.write_to(&source).expect("writes");
    let source_bytes = fs::read(&source).expect("reads");

    let mut card = Card::from_image(&source).expect("opens");
    card.put_bytes(b"app".to_vec(), "/plugins/hello/app.bin")
        .expect("puts");
    card.set_home_app("/plugins/hello/app.bin").expect("merges");
    let copy = folder.join("copy.img");
    card.write_to(&copy).expect("writes");

    assert_eq!(read_back(&copy, "/book.epub"), Some(b"book".to_vec()));
    assert_eq!(
        read_back(&copy, "/plugins/hello/app.bin"),
        Some(b"app".to_vec())
    );
    assert_eq!(
        read_back(&copy, SETTINGS_PATH),
        Some(
            br#"{"fontSize":14,"customHomeApp":"/plugins/hello/app.bin","pluginsEnabled":1}"#
                .to_vec()
        )
    );
    assert!(
        fs::read(&source).ok() == Some(source_bytes),
        "the source is untouched"
    );
}

#[test]
fn replaces_a_file_already_on_the_card() {
    let folder = scratch("replace");
    let mut original = Card::blank(40).expect("a FAT32 size");
    original
        .put_bytes(vec![7; 3000], "/notes.txt")
        .expect("puts");
    let source = folder.join("source.img");
    original.write_to(&source).expect("writes");
    let mut card = Card::from_image(&source).expect("opens");
    card.put_bytes(b"short".to_vec(), "/NOTES.TXT")
        .expect("puts");
    let copy = folder.join("copy.img");
    card.write_to(&copy).expect("writes");
    assert_eq!(read_back(&copy, "/notes.txt"), Some(b"short".to_vec()));
}

#[test]
fn will_not_write_over_its_source() {
    let folder = scratch("source");
    let source = folder.join("source.img");
    Card::blank(40)
        .expect("a FAT32 size")
        .write_to(&source)
        .expect("writes");
    let card = Card::from_image(&source).expect("opens");
    assert!(matches!(
        card.write_to(&source),
        Err(CardError::DestinationIsSource)
    ));
}

#[test]
fn refuses_a_file_that_is_not_a_card() {
    let folder = scratch("not-a-card");
    let path = folder.join("zeros.img");
    fs::write(&path, vec![0_u8; 4096]).expect("writes");
    assert!(matches!(
        Card::from_image(&path),
        Err(CardError::NoFat32Partition)
    ));
}
