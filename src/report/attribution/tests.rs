use std::path::{Path, PathBuf};

use crate::image::elf::Elf;
use crate::report::attribution::crates::{Crates, Source};
use crate::report::attribution::dwarf::{charge, instructions, pick};
use crate::report::attribution::rodata::{Kind, classify};
use crate::report::attribution::symbols::{by_type, drop_glue_of, owner_of, type_path};
use crate::report::attribution::text::text;
use crate::report::attribution::{By, attribute, from_parts};

/// tests/fixtures/attribution/fixture.elf: built from fixture.rs beside it,
/// with its sources at /fixture and the toolchain's at /rustc/1.100.1.
fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/attribution/fixture.elf")
}

fn fixture_crates() -> Crates {
    Crates::from_metadata(
        r#"{"packages": [
            {"name": "fixture", "manifest_path": "/fixture/Cargo.toml"},
            {"name": "inner", "manifest_path": "/fixture/inner/Cargo.toml"}
        ]}"#,
    )
    .unwrap()
}

fn source(krate: &str, path: &str) -> Source {
    Source {
        krate: krate.into(),
        path: path.into(),
    }
}

#[test]
fn a_file_belongs_to_the_package_whose_folder_holds_it() {
    let crates = fixture_crates();
    assert_eq!(
        crates.source("/fixture/src/main.rs"),
        source("fixture", "src/main.rs")
    );
    // The deeper package wins.
    assert_eq!(
        crates.source("/fixture/inner/src/lib.rs"),
        source("inner", "src/lib.rs")
    );
    // A file reached through `..` (include!) keeps to its package.
    assert_eq!(
        crates.source("/fixture/src/../../dessen.rs"),
        source("fixture", "../dessen.rs")
    );
    assert_eq!(
        crates.source("/rustc/1.100.1/library/core/src/ptr/mod.rs"),
        source("core", "src/ptr/mod.rs")
    );
    assert_eq!(
        crates.source("/home/me/.cargo/registry/src/index.crates.io-1/compiler_builtins-0.1.160/src/mem/mod.rs"),
        source("compiler_builtins", "src/mem/mod.rs")
    );
    assert_eq!(crates.source("/somewhere/else.rs").krate, "(other)");
}

#[test]
fn a_file_is_in_its_top_folder() {
    assert_eq!(
        source("xpui", "src/layout/stack/mod.rs").folder(),
        "layout/"
    );
    assert_eq!(source("xpui", "src/geometry.rs").folder(), "geometry.rs");
    assert_eq!(source("dessen", "../dessen.rs").folder(), "../");
}

#[test]
fn code_is_charged_to_the_innermost_frame_outside_core_and_alloc() {
    let inlined = [
        source("core", "src/ptr/mod.rs"),
        source("alloc", "src/vec/mod.rs"),
        source("xpui", "src/host/shapes.rs"),
        source("app", "src/main.rs"),
    ];
    assert_eq!(pick(&inlined), Some(&inlined[2]));
    let library = [
        source("core", "src/ptr/mod.rs"),
        source("core", "src/option.rs"),
    ];
    assert_eq!(pick(&library), Some(&library[0]), "all core: the innermost");
    assert_eq!(pick(&[]), None);
}

#[test]
fn a_function_belongs_to_its_type() {
    let owner = |name: &str| owner_of(name);
    assert_eq!(
        owner("<xpui::layout::stack::Stack<M, (A, B)> as xpui::view::engine::Node<M>>::render"),
        Some(("xpui::layout::stack::Stack".into(), Some("Node".into())))
    );
    assert_eq!(
        owner("<xpui::screen::runtime::Runtime<dyn xpui::Page<()>>>::build::{closure#0}"),
        Some(("xpui::screen::runtime::Runtime".into(), None))
    );
    assert_eq!(
        owner("xpui::screen::navigation::bar::Bar::new"),
        Some(("xpui::screen::navigation::bar::Bar".into(), None))
    );
    assert_eq!(
        owner("<&mut [u8] as core::fmt::Debug>::fmt"),
        Some(("[u8]".into(), Some("Debug".into())))
    );
    assert_eq!(
        owner("xpui::host::text_layout::cut"),
        None,
        "a free function"
    );
    assert_eq!(
        drop_glue_of("core::ptr::drop_glue::<xpui::view::trigger::Trigger<opds::Msg>>"),
        Some("xpui::view::trigger::Trigger".into())
    );
    assert_eq!(
        drop_glue_of("core::ptr::drop_in_place::<alloc::vec::Vec<u8>>"),
        Some("alloc::vec::Vec".into())
    );
    assert_eq!(drop_glue_of("core::ptr::write::<u8>"), None);
    assert_eq!(type_path("&dyn xpui::Page<()>"), "xpui::Page");
}

#[test]
fn compressed_instructions_are_two_bytes() {
    // addi a0, zero, 7; c.li a0, 5; addi a1, a0, 10 (at 6, 2 past a word);
    // c.jr ra.
    let code = [
        0x13, 0x05, 0x70, 0x00, 0x15, 0x45, 0x93, 0x05, 0xa5, 0x00, 0x82, 0x80,
    ];
    assert_eq!(
        instructions(&code, 0x100, &[0x100]),
        [(0x100, 4), (0x104, 2), (0x106, 4), (0x10a, 2)]
    );
    // Data that looks like the first half of a 32-bit instruction stops at
    // the function after it, and at the end of the code.
    assert_eq!(
        instructions(&[0x03, 0x00, 0x15, 0x45, 0x13], 0, &[2]),
        [(0, 2), (2, 2), (4, 1)]
    );
}

#[test]
fn the_fixture_is_charged_to_its_crate_and_core() {
    let elf = Elf::read(&fixture()).unwrap();
    let charged = charge(&elf, &fixture_crates()).unwrap();
    let text = elf.section(".text").unwrap().size;
    let total: u32 = charged.sources.values().sum::<u32>() + charged.unknown.values().sum::<u32>();
    assert_eq!(total, text, "every instruction is charged once");
    // Drop glue is core's own code, with nothing of the app's inlined.
    assert_eq!(
        charged
            .sources
            .get(&("core".into(), "src/ptr/mod.rs".into())),
        Some(&12)
    );
    // Core's helpers inlined into the app are the app's.
    assert_eq!(
        charged
            .sources
            .get(&("fixture".into(), "fixture.rs".into())),
        Some(&(text - 12))
    );
    assert!(charged.unknown.is_empty(), "{:?}", charged.unknown);
}

#[test]
fn the_fixture_has_its_types_and_drop_glue() {
    let elf = Elf::read(&fixture()).unwrap();
    let grouped = by_type(&elf);
    let square = &grouped.types["fixture::Square"];
    assert_eq!((square.bytes, square.functions), (12 + 16, 2));
    assert_eq!(square.traits, ["Shape"]);
    let guard = &grouped.types["fixture::Guard"];
    assert_eq!(
        (guard.functions, guard.traits.as_slice()),
        (1, ["Drop".to_string()].as_slice())
    );
    let glue = &grouped.drop_glue["fixture::Strip"];
    assert_eq!((glue.bytes, glue.functions), (12, 1));
    assert!(
        !grouped.types.contains_key("fixture::pick"),
        "free functions have no type"
    );
}

#[test]
fn the_fixture_rodata_is_told_apart() {
    let rodata = classify(&Elf::read(&fixture()).unwrap());
    assert_eq!(rodata.size, 110);
    // Square's (no drop) and Strip's (with its drop glue): 3 words and 2 methods each.
    assert_eq!(
        rodata.vtables,
        Kind {
            count: 2,
            bytes: 40
        }
    );
    assert_eq!(
        rodata.vtables_by_trait,
        [(
            "Shape".to_string(),
            Kind {
                count: 2,
                bytes: 40
            }
        )]
    );
    // The match in `branch`: six arms.
    assert_eq!(
        rodata.jump_tables,
        Kind {
            count: 1,
            bytes: 24
        }
    );
    assert_eq!(
        rodata.strings,
        Kind {
            count: 1,
            bytes: 38
        }
    );
    assert_eq!(
        rodata.named,
        [
            ("fixture::pick::SQUARE".to_string(), 4),
            ("fixture::pick::SQUARE_TOO".to_string(), 4)
        ]
    );
    assert_eq!(rodata.other, 0);
}

#[test]
fn the_report_groups_what_it_was_asked_for() {
    let elf = Elf::read(&fixture()).unwrap();
    let charged = charge(&elf, &fixture_crates()).unwrap();
    let attribution = from_parts(&charged, by_type(&elf), classify(&elf));
    let names: Vec<&str> = attribution
        .crates
        .iter()
        .map(|entry| entry.name.as_str())
        .collect();
    assert_eq!(names, ["fixture", "core"]);
    assert_eq!(attribution.folders[0].name, "fixture fixture.rs");
    assert_eq!(attribution.drop_glue[0].name, "fixture::Strip");
    let shown = text(&attribution, &[By::Crate, By::Type], 3);
    assert!(shown.contains("code by crate"), "{shown}");
    assert!(shown.contains("2 fns  fixture::Square  (Shape)"), "{shown}");
    assert!(shown.contains("40 B  vtables (2)"), "{shown}");
    assert!(!shown.contains("code by file"), "{shown}");
    // The same ELF as its own release build: nothing differs.
    let same = attribute(&fixture(), &fixture(), &fixture_crates()).unwrap();
    assert_eq!(same.differs, None);
}
