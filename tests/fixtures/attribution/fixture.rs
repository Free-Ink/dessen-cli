//! A small program for dsn's attribution tests (src/report/attribution):
//! traits called through `dyn` (two vtables, one with drop glue), a `match`
//! that becomes a jump table, strings, and core helpers inlined into it.
//!
//! fixture.elf is built from it, in this folder, with Rust 1.100.1:
//!
//! ```sh
//! rustc --edition 2024 --target riscv32im-unknown-none-elf -C opt-level=z \
//!   -C panic=abort -C debuginfo=limited -C link-arg=-e -C link-arg=main \
//!   -C link-arg=--image-base=0 -C link-arg=-Ttext=0x10 -C link-arg=--icf=all \
//!   --remap-path-prefix=$(pwd)=/fixture \
//!   --remap-path-prefix=$(rustc --print sysroot)/lib/rustlib/src/rust=/rustc/1.100.1 \
//!   --crate-name fixture fixture.rs -o fixture.elf
//! ```
#![no_std]
#![no_main]

use core::panic::PanicInfo;

pub trait Shape {
    fn area(&self) -> u32;
    fn name(&self) -> &'static str;
}

pub struct Square(pub u32);
pub struct Strip(pub u32, pub u32, pub Guard);

impl Shape for Square {
    fn area(&self) -> u32 {
        self.0.wrapping_mul(self.0)
    }
    fn name(&self) -> &'static str {
        "a square of some size"
    }
}

impl Shape for Strip {
    fn area(&self) -> u32 {
        self.0.saturating_mul(self.1)
    }
    fn name(&self) -> &'static str {
        "a long thin strip"
    }
}

pub struct Guard(pub u32);

impl Drop for Guard {
    #[inline(never)]
    fn drop(&mut self) {
        unsafe { core::ptr::write_volatile(0x4000 as *mut u32, self.0) };
    }
}

#[inline(never)]
fn pick(which: u32) -> &'static dyn Shape {
    static SQUARE: Square = Square(3);
    static SQUARE_TOO: Square = Square(4);
    core::hint::black_box(if which & 1 == 0 { &SQUARE } else { &SQUARE_TOO })
}

/// A shape made here and dropped through its vtable.
#[inline(never)]
fn strip(which: u32, place: &mut core::mem::MaybeUninit<Strip>) -> &mut dyn Shape {
    core::hint::black_box(place.write(Strip(2, which, Guard(which))))
}

fn put(address: usize, value: u32) {
    unsafe { core::ptr::write_volatile(address as *mut u32, value) };
}

#[inline(never)]
fn branch(which: u32, value: u32) {
    match which {
        0 => put(0x4010, value),
        1 => put(0x4020, value.wrapping_add(3)),
        2 => put(0x4030, value ^ 0x55),
        3 => put(0x4040, value << 3),
        4 => put(0x4050, value.wrapping_mul(7)),
        5 => put(0x4060, value >> 2),
        _ => put(0x4070, 0),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn main() -> u32 {
    let which = unsafe { core::ptr::read_volatile(0x4004 as *const u32) };
    let guard = Guard(which);
    let shape = pick(which);
    branch(which, shape.area());
    let mut place = core::mem::MaybeUninit::uninit();
    let made = strip(which, &mut place);
    let total = made.area() + shape.name().len() as u32 + made.name().len() as u32;
    unsafe { core::ptr::drop_in_place(made as *mut dyn Shape) };
    drop(guard);
    total
}

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    loop {}
}
