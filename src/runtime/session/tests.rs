use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::runtime::session::pixels;
use crate::runtime::version;

/// One session at a time in a process: the tests that open one take turns.
pub(crate) fn one_at_a_time() -> MutexGuard<'static, ()> {
    static TURN: Mutex<()> = Mutex::new(());
    TURN.lock().unwrap_or_else(PoisonError::into_inner)
}

#[test]
fn the_version_is_the_one_dsn_names() {
    assert_eq!(version(), env!("DESSEN_VERSION"));
    assert_eq!(version().split('.').count(), 3, "{}", version());
}

#[test]
fn sizes_must_fit_the_runner() {
    assert_eq!(pixels(480, 800), Ok((480, 800)));
    assert!(pixels(0, 800).is_err());
    assert!(pixels(40_000, 800).is_err());
}

#[test]
fn the_storage_root_gives_the_shelf() {
    use crate::runtime::answer::State;
    use crate::runtime::options::Options;
    use crate::runtime::session::Session;
    let _turn = one_at_a_time();
    // The runner reads the storage root's .dessen/shelf.tsv before it loads
    // the image, so a missing image shows which of the two it got to.
    let root = std::env::temp_dir().join(format!("dsn-shelf-{}", std::process::id()));
    std::fs::create_dir_all(root.join(".dessen")).unwrap();
    std::fs::write(root.join(".dessen/shelf.tsv"), "/books/a.epub Title\n").unwrap();
    let mut options = Options::new("/nowhere/app.bin");
    options.fs_root = Some(root.clone());
    let (session, answer) = Session::open(&options).expect("a session");
    assert_eq!(answer.state, State::Failed(2));
    let error = answer.error.unwrap_or_default();
    assert!(error.contains(".dessen/shelf.tsv:1: a book is"), "{error}");
    drop(session);
    std::fs::write(
        root.join(".dessen/shelf.tsv"),
        "/books/a.epub\tTitle\tAuthor\t-1\n",
    )
    .unwrap();
    let (_session, answer) = Session::open(&options).expect("a session");
    let error = answer.error.unwrap_or_default();
    assert!(error.contains("/nowhere/app.bin"), "{error}");
    std::fs::remove_dir_all(&root).unwrap();
}

/// RV32IM instructions, for the hand-made images below.
pub(crate) mod encode {
    pub fn add_immediate(target: u32, source: u32, value: i32) -> u32 {
        (value.cast_unsigned() & 0xfff) << 20 | source << 15 | target << 7 | 0x13
    }

    pub fn store_word(value: u32, base: u32, offset: i32) -> u32 {
        let offset = offset.cast_unsigned() & 0xfff;
        (offset >> 5) << 25 | value << 20 | base << 15 | 2 << 12 | (offset & 0x1f) << 7 | 0x23
    }

    pub const CALL: u32 = 0x73;

    /// `beq x0, x0, -8`: back two instructions.
    pub const BACK_TWO: u32 = 0xfe00_0ce3;
}

/// An image that asks for the cover of the book `/`, 8 px high, and ends
/// with what `dsn_book_cover` answered: its length, or 0 for no cover.
fn cover_image() -> Vec<u8> {
    use encode::{CALL, add_immediate, store_word};
    let (path, path_length, height, pixels, room, call_number, slash) = (10, 11, 12, 13, 14, 17, 5);
    let code = [
        add_immediate(slash, 0, i32::from(b'/')),
        add_immediate(path, 0, 512),
        store_word(slash, path, 0),
        add_immediate(path_length, 0, 1),
        add_immediate(height, 0, 8),
        add_immediate(pixels, 0, 1024),
        add_immediate(room, 0, 256),
        add_immediate(call_number, 0, 105), // book_cover
        CALL,
        add_immediate(call_number, 0, 0), // exit, with the answer
        CALL,
    ];
    let header = [0x314e_5344_u32, 4096, 16, 1];
    header
        .iter()
        .chain(code.iter())
        .flat_map(|word| word.to_le_bytes())
        .collect()
}

#[test]
fn covers_give_every_book_a_cover() {
    use crate::runtime::answer::State;
    use crate::runtime::options::Options;
    use crate::runtime::session::Session;
    let _turn = one_at_a_time();
    let path = std::env::temp_dir().join(format!("dsn-covers-{}.bin", std::process::id()));
    std::fs::write(&path, cover_image()).unwrap();
    let mut options = Options::new(&path);
    options.pictures = false;
    let ended = |options: &Options| Session::open(options).expect("a session").1.state;
    assert_eq!(ended(&options), State::Ended(0), "no cover");
    options.covers = true;
    // 6 by 8 pixels (3:4), a byte a row, after its 4-byte size.
    assert_eq!(ended(&options), State::Ended(4 + 8));
    std::fs::remove_file(path).unwrap();
}

/// An image of 4,096 bytes that lays out a heap's free list the way
/// dessen's `Heap` does (arena 1,024 to 1,536, its head at 1,536): a free
/// block of 64 bytes at 1,088 whose next is `next_of_first`, and one of 256
/// at 1,280. It writes a word inside the second (at 1,400), a used word at
/// 1,200, and 256 bytes down the stack, then waits for events forever.
fn heap_image(next_of_first: i32) -> Vec<u8> {
    use encode::{BACK_TWO, CALL, add_immediate, store_word};
    let (first, second, state, size, used) = (5, 6, 7, 28, 29);
    let (stack, call_number) = (2, 17);
    let code = [
        add_immediate(first, 0, 1088),
        add_immediate(second, 0, next_of_first),
        add_immediate(state, 0, 1536),
        store_word(first, state, 0),
        add_immediate(size, 0, 64),
        store_word(size, first, 0),
        store_word(second, first, 4),
        add_immediate(second, 0, 1280),
        add_immediate(size, 0, 256),
        store_word(size, second, 0),
        store_word(0, second, 4),
        store_word(size, second, 120),
        add_immediate(used, 0, 1200),
        store_word(size, used, 0),
        add_immediate(stack, stack, -256),
        store_word(size, stack, 0),
        add_immediate(stack, stack, 256),
        add_immediate(call_number, 0, 1), // wait_event
        CALL,
        BACK_TWO,
    ];
    let header = [0x314e_5344_u32, 4096, 16, 1];
    header
        .iter()
        .chain(code.iter())
        .flat_map(|word| word.to_le_bytes())
        .collect()
}

/// Runs `image` painted as dsn paints a dessen heap, and gives the session.
fn painted(name: &str, image: &[u8]) -> (crate::runtime::session::Session, std::path::PathBuf) {
    use crate::runtime::options::{Options, Paint};
    let path = std::env::temp_dir().join(format!("dsn-{name}-{}.bin", std::process::id()));
    std::fs::write(&path, image).unwrap();
    let mut options = Options::new(&path);
    options.pictures = false;
    options.paint = Some(Paint {
        heap_start: 1024,
        heap_length: 512,
        stack_start: 2048,
    });
    let (session, answer) = crate::runtime::session::Session::open(&options).expect("a session");
    assert_eq!(
        answer.state,
        crate::runtime::answer::State::Waiting,
        "{answer:?}"
    );
    (session, path)
}

#[test]
fn a_repaint_measures_each_step_on_its_own() {
    use crate::runtime::options::Peaks;
    let _turn = one_at_a_time();
    let (mut session, path) = painted("repaint", &heap_image(1280));
    // The whole start: the word in the free block is the highest.
    let start = Peaks {
        heap: 1404 - 1024,
        stack: 256,
        free: 4096 - 256 - 2048,
    };
    assert_eq!(session.peaks(), Some(start));
    let instructions = session.instructions();
    assert_eq!(instructions, 19, "up to the first wait");
    assert_eq!(session.repaint(), Some(true));
    // Painted again: the free blocks past their nodes and the stack below
    // the stack pointer; the second block's node is now the highest.
    let rest = Peaks {
        heap: 1288 - 1024,
        stack: 0,
        free: 2048,
    };
    assert_eq!(session.peaks(), Some(rest));
    session.events("c");
    assert_eq!(session.instructions(), instructions + 3);
    assert_eq!(session.peaks(), Some(rest));
    drop(session);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn a_free_list_out_of_order_is_not_painted() {
    let _turn = one_at_a_time();
    // The first block's next is below it: not a list dessen's heap keeps.
    let (mut session, path) = painted("unordered", &heap_image(1032));
    assert_eq!(session.repaint(), Some(false));
    // Only the stack was painted again; the word in the "free" block stays.
    let peaks = session.peaks().unwrap();
    assert_eq!((peaks.heap, peaks.stack), (1404 - 1024, 0));
    drop(session);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn nothing_to_repaint_without_a_paint() {
    let _turn = one_at_a_time();
    let path = std::env::temp_dir().join(format!("dsn-unpainted-{}.bin", std::process::id()));
    std::fs::write(&path, heap_image(1280)).unwrap();
    let mut options = crate::runtime::options::Options::new(&path);
    options.pictures = false;
    let (mut session, _) = crate::runtime::session::Session::open(&options).unwrap();
    assert_eq!(session.repaint(), None);
    assert_eq!(session.peaks(), None);
    drop(session);
    std::fs::remove_file(path).unwrap();
}
