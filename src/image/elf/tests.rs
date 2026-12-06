use crate::image::elf::Elf;

#[test]
fn refuses_what_is_not_an_elf() {
    let problem = Elf::parse(b"DSN1 and more bytes".to_vec()).err().unwrap();
    assert_eq!(problem.to_string(), "no ELF magic number");
    let truncated = Elf::parse(b"\x7fEL".to_vec()).err().unwrap();
    assert!(truncated.to_string().contains("past the end"));
}

#[test]
fn refuses_a_64_bit_elf() {
    let mut bytes = b"\x7fELF".to_vec();
    bytes.extend([2, 1]);
    bytes.resize(64, 0);
    let problem = Elf::parse(bytes).err().unwrap();
    assert_eq!(problem.to_string(), "not a 32-bit ELF");
}
