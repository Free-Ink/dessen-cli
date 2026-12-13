use crate::image::elf::Elf;
use crate::image::flatten::flatten;
use crate::image::header::{COMPRESSED, Header, MAGIC};

fn header_bytes(magic: u32, memory_size: u32) -> Vec<u8> {
    words([magic, memory_size, 0x10, 1])
}

fn words(header: [u32; 4]) -> Vec<u8> {
    header.iter().flat_map(|word| word.to_le_bytes()).collect()
}

#[test]
fn reads_the_header() {
    let header = Header::read(&header_bytes(MAGIC, 65_536)).unwrap();
    assert_eq!(
        header,
        Header {
            memory_size: 65_536,
            entry: 0x10,
            api_version: 1,
            compressed: false,
        }
    );
    assert_eq!(header.instruction_set(), "RV32IM");
}

#[test]
fn the_top_bit_of_the_version_says_compressed_code() {
    let header = Header::read(&words([MAGIC, 65_536, 0x10, 1 | COMPRESSED])).unwrap();
    assert_eq!((header.api_version, header.compressed), (1, true));
    assert_eq!(header.instruction_set(), "RV32IMC");
}

/// Against real apps: every `<app>.bin` in `DSN_IMAGE_DIR`, cut by
/// `llvm-objcopy -O binary` from `<app>` in `DSN_ELF_DIR`, must be what
/// [`flatten`] cuts. dessen-apps' builds are such a pair of folders.
#[test]
#[ignore = "needs built apps: set DSN_ELF_DIR and DSN_IMAGE_DIR"]
fn cuts_what_objcopy_cuts() {
    let elves = std::path::PathBuf::from(std::env::var_os("DSN_ELF_DIR").unwrap());
    let images = std::path::PathBuf::from(std::env::var_os("DSN_IMAGE_DIR").unwrap());
    let mut compared = 0;
    for entry in std::fs::read_dir(&images).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|extension| extension != "bin") {
            continue;
        }
        let name = path.file_stem().unwrap();
        let elf = Elf::read(&elves.join(name)).unwrap();
        let cut = flatten(&elf).unwrap();
        assert!(
            cut == std::fs::read(&path).unwrap(),
            "{} differs",
            path.display()
        );
        compared += 1;
    }
    assert!(compared > 0, "no images in {}", images.display());
    println!("{compared} images cut as objcopy cuts them");
}

#[test]
fn refuses_an_image_without_the_magic_number() {
    let problem = Header::read(&header_bytes(0x464c_457f, 65_536)).unwrap_err();
    assert!(problem.to_string().contains("does not start with DSN1"));
    let short = Header::read(&[0x44, 0x53]).unwrap_err();
    assert!(short.to_string().contains("too short"));
}
