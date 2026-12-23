//! Compiles dessen's desktop runner (without its `main`)
//! and the C interface in `native/` into one static library, as dessen's
//! Makefile compiles `build/dessen-rvc`: with the desktop calls
//! (`DESSEN_DESKTOP`: describe, panic), which a firmware leaves out, and a VM
//! with the compressed instructions (`DVM_RVC=1`), so dsn runs an app built
//! for RV32IM or RV32IMC.
//!
//! The sources come from a dessen checkout and a FreeInk SDK checkout:
//! `DESSEN_DIR` and `FREEINK_SDK_DIR`, else `vendor/dessen` and
//! `vendor/freeink-sdk` in this repository, else a `dessen` folder beside it
//! or one of its parents (as the repositories sit side by side) with
//! `freeink-sdk` beside dessen, as in dessen's Makefile.
//!
//! In a git checkout it also writes `compile_commands.json` at the
//! repository's root: the same compiler, flags and files, for clangd. With
//! it, an editor jumps from `native/` into dessen's and the SDK's sources
//! (`.vscode/` and `.zed/` point clangd at it; CONTRIBUTING.md says more).

use std::env;
use std::fmt::Write;
use std::path::{Path, PathBuf};

/// The runner's C++ sources, in dessen (Makefile: `RUNNER_SRC`, the binding,
/// the desktop services and their image converter, `build/image.o`).
const DESSEN_SOURCES: [&str; 5] = [
    "host/Session.cpp",
    "host/Png.cpp",
    "freeink/DessenFreeInk.cpp",
    "host/DesktopServices.cpp",
    "host/Image.cpp",
];

/// What the sources read besides themselves: a change rebuilds.
const DESSEN_WATCHED: [&str; 20] = [
    "vm",
    "sdk/dessen_abi.h",
    "sdk/dessen_calls.h",
    "sdk/dessen_sysnums.h",
    "freeink",
    "host/Session.h",
    "host/Session.cpp",
    "host/Png.cpp",
    "host/Png.h",
    "host/Snapshot.h",
    "host/Describe.h",
    "host/Manifest.h",
    "host/TraceTarget.h",
    "host/Input.h",
    "host/DesktopServices.h",
    "host/DesktopServices.cpp",
    "host/Image.cpp",
    "host/Image.h",
    "host/stb_image.h",
    "host/Version.h",
];

fn main() {
    println!("cargo:rerun-if-env-changed=DESSEN_DIR");
    println!("cargo:rerun-if-env-changed=FREEINK_SDK_DIR");
    println!("cargo:rerun-if-changed=native");
    println!("cargo:rerun-if-changed=build.rs");

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("cargo sets it"));
    let dessen = dessen_dir(&manifest_dir);
    let sdk = env::var_os("FREEINK_SDK_DIR").map_or_else(
        || {
            let vendored = manifest_dir.join("vendor/freeink-sdk");
            if vendored.is_dir() {
                return vendored;
            }
            dessen
                .parent()
                .map_or_else(PathBuf::new, |parent| parent.join("freeink-sdk"))
        },
        PathBuf::from,
    );
    let ui = sdk.join("libs/ui/FreeInkUI");
    for (what, path) in [
        ("dessen (DESSEN_DIR)", dessen.join("vm/dessen_vm.c")),
        (
            "the FreeInk SDK (FREEINK_SDK_DIR)",
            ui.join("src/FreeInkUI.cpp"),
        ),
        (
            "dessen's generated files (`python3 tools/gen_api.py` in dessen)",
            dessen.join("freeink/dessen_dispatch.inc"),
        ),
    ] {
        assert!(path.is_file(), "no {what}: {} is missing", path.display());
    }
    for watched in DESSEN_WATCHED {
        println!("cargo:rerun-if-changed={}", dessen.join(watched).display());
    }
    println!(
        "cargo:rerun-if-changed={}",
        ui.join("src/FreeInkUI.cpp").display()
    );
    println!("cargo:rerun-if-changed={}", ui.join("include").display());
    println!("cargo:rerun-if-changed={}", ui.join("tools").display());

    // The runtime's version, for `dsn --version`.
    let header = dessen.join("host/Version.h");
    let text = std::fs::read_to_string(&header).expect("dessen's host/Version.h");
    let version = text
        .lines()
        .find_map(|line| line.strip_prefix("#define DESSEN_RUNNER_VERSION "))
        .map(|quoted| quoted.trim().trim_matches('"'))
        .expect("DESSEN_RUNNER_VERSION in host/Version.h");
    println!("cargo:rustc-env=DESSEN_VERSION={version}");
    // The release tarball `dsn self-update` takes: dsn-<target>.tar.gz.
    println!(
        "cargo:rustc-env=DSN_TARGET={}",
        env::var("TARGET").expect("cargo sets TARGET")
    );

    // The interpreter, C (Makefile: build/dessen_vm-rvc.o), with the
    // compressed instructions: a device's default VM has none and refuses
    // an RV32IMC app, but dsn runs both. Both libraries are built with -O3,
    // a few percent faster than dessen's -O2 on the screen tests.
    let vm_sources = [dessen.join("vm/dessen_vm.c")];
    let mut vm = cc::Build::new();
    vm.files(&vm_sources)
        .include(dessen.join("vm"))
        .include(dessen.join("sdk"))
        .define("DVM_RVC", "1")
        .opt_level(3)
        .warnings(false);

    // The runner and the binding, C++17 (Makefile: HOSTFLAGS and SNAPFLAGS),
    // with the desktop calls; `DVM_RVC` as the interpreter has it, for every
    // file that includes `vm/dessen_vm.h`.
    let mut runner = cc::Build::new();
    runner
        .cpp(true)
        .std("c++17")
        .define("DESSEN_DESKTOP", None)
        .define("DVM_RVC", "1")
        .opt_level(3)
        .warnings(false)
        .include(manifest_dir.join("native"))
        .include(ui.join("include"))
        .include(ui.join("tools"));
    let mut runner_sources = vec![
        manifest_dir.join("native/dessen_runtime.cpp"),
        ui.join("src/FreeInkUI.cpp"),
    ];
    runner_sources.extend(DESSEN_SOURCES.iter().map(|source| dessen.join(source)));
    runner.files(&runner_sources);
    for folder in ["vm", "sdk", "freeink", "host"] {
        runner.include(dessen.join(folder));
    }
    // Headers of the libraries the desktop services use, from the crates that
    // link them: libcrypto (openssl-sys) and zlib (libz-sys; bundled, so the
    // header is its own; otherwise the system's).
    for variable in ["DEP_OPENSSL_INCLUDE", "DEP_Z_INCLUDE"] {
        if let Some(paths) = env::var_os(variable) {
            for path in env::split_paths(&paths) {
                runner.include(path);
            }
        }
    }
    if manifest_dir.join(".git").exists() {
        write_compile_commands(
            &manifest_dir,
            &[(&vm, &vm_sources), (&runner, &runner_sources)],
        );
    }
    // The runner before the interpreter it calls: each compile() tells rustc
    // to link its library, in that order, and GNU ld (Linux on arm64) looks
    // in a library only for what the ones before it still need.
    runner.compile("dessen_runner");
    vm.compile("dessen_vm");
}

/// `compile_commands.json` at the root of a checkout: each source with the
/// command `cc` compiles it with. Written only when it changes, so an
/// editor's clangd does not reload for nothing. A packaged crate has no
/// `.git` and gets none: a build may not write in its sources.
fn write_compile_commands(root: &Path, builds: &[(&cc::Build, &[PathBuf])]) {
    let mut entries = Vec::new();
    for (build, sources) in builds {
        let compiler = build.get_compiler();
        for source in *sources {
            let mut arguments = vec![compiler.path().display().to_string()];
            arguments.extend(
                compiler
                    .args()
                    .iter()
                    .map(|argument| argument.to_string_lossy().into_owned()),
            );
            arguments.push("-c".into());
            arguments.push(source.display().to_string());
            let arguments: Vec<String> = arguments
                .iter()
                .map(|argument| json_string(argument))
                .collect();
            entries.push(format!(
                "  {{\n    \"directory\": {},\n    \"file\": {},\n    \"arguments\": [{}]\n  }}",
                json_string(&root.display().to_string()),
                json_string(&source.display().to_string()),
                arguments.join(", ")
            ));
        }
    }
    let text = format!("[\n{}\n]\n", entries.join(",\n"));
    let path = root.join("compile_commands.json");
    if std::fs::read_to_string(&path).ok().as_deref() != Some(text.as_str()) {
        // Only a help for editors: a build goes on without it.
        if let Err(problem) = std::fs::write(&path, text) {
            println!("cargo:warning=cannot write {}: {problem}", path.display());
        }
    }
}

/// `text` as a JSON string.
fn json_string(text: &str) -> String {
    let mut quoted = String::from("\"");
    for character in text.chars() {
        match character {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            '\n' => quoted.push_str("\\n"),
            control if control.is_control() => {
                let _ = write!(quoted, "\\u{:04x}", u32::from(control));
            }
            other => quoted.push(other),
        }
    }
    quoted.push('"');
    quoted
}

/// `DESSEN_DIR`, else `vendor/dessen`, else a `dessen` checkout beside this
/// repository or one of its parents.
fn dessen_dir(manifest_dir: &Path) -> PathBuf {
    if let Some(dir) = env::var_os("DESSEN_DIR") {
        return PathBuf::from(dir);
    }
    let vendored = manifest_dir.join("vendor/dessen");
    if vendored.join("vm/dessen_vm.c").is_file() {
        return vendored;
    }
    manifest_dir
        .ancestors()
        .skip(1)
        .map(|ancestor| ancestor.join("dessen"))
        .find(|candidate| candidate.join("vm/dessen_vm.c").is_file())
        .unwrap_or_else(|| manifest_dir.join("vendor/dessen"))
}
