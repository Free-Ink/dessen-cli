use crate::compile::test_rustflags;

#[test]
fn the_test_build_reports_the_whole_panic() {
    assert_eq!(
        test_rustflags("riscv32imc-unknown-none-elf"),
        "target.riscv32imc-unknown-none-elf.rustflags=[\"-C\", \"link-arg=--defsym=APP_MEM=1048576\", \
         \"--cfg\", \"dessen_panic_message\"]"
    );
}
