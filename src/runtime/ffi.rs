//! The C interface of `native/dessen_runtime.h`, and the one place with `unsafe`:
//! [`Handle`] owns a session and turns each call into a safe one.
#![allow(unsafe_code)]

use std::ffi::{CStr, CString, c_char, c_int};
use std::ptr::NonNull;

// Linked for the desktop services (libcrypto) and the pictures (zlib): the
// runner's C++ calls them, Rust does not.
use libz_sys as _;
use openssl_sys as _;

/// `dessen_options` in `native/dessen_runtime.h`.
#[repr(C)]
pub struct RawOptions {
    pub image: *const c_char,
    pub manifest: *const c_char,
    pub fs_root: *const c_char,
    pub net_root: *const c_char,
    pub now: i64,
    pub seed: u32,
    pub width: i16,
    pub height: i16,
    pub has_touch: u8,
    pub has_buttons: u8,
    pub has_psram: u8,
    pub pictures: u8,
    pub covers: u8,
}

/// The opaque `dessen_session`.
#[repr(C)]
struct RawSession {
    _private: [u8; 0],
}

unsafe extern "C" {
    fn dessen_version() -> *const c_char;
    fn dessen_open(options: *const RawOptions) -> *mut RawSession;
    fn dessen_close(session: *mut RawSession);
    fn dessen_paint(
        session: *mut RawSession,
        heap_start: u32,
        heap_length: u32,
        stack_start: u32,
    ) -> c_int;
    fn dessen_measure(
        session: *mut RawSession,
        heap: *mut u32,
        stack: *mut u32,
        free_bytes: *mut u32,
    ) -> c_int;
    fn dessen_repaint(session: *mut RawSession) -> c_int;
    fn dessen_instructions(session: *const RawSession) -> u64;
    fn dessen_run(session: *mut RawSession) -> c_int;
    fn dessen_events(session: *mut RawSession, text: *const c_char, length: usize) -> c_int;
    fn dessen_line_count(session: *const RawSession) -> usize;
    fn dessen_line(session: *const RawSession, index: usize, length: *mut usize) -> *const u8;
    fn dessen_error(session: *const RawSession, length: *mut usize) -> *const u8;
    fn dessen_state(session: *const RawSession, status: *mut i32) -> c_int;
    fn dessen_png(session: *mut RawSession, length: *mut usize) -> *const u8;
    fn dessen_back_button(session: *const RawSession, rect: *mut i32) -> c_int;
}

/// `DESSEN_ENDED` and `DESSEN_FAILED` (anything else is `DESSEN_WAITING`).
pub const ENDED: c_int = 1;
pub const FAILED: c_int = 2;

/// The runner's version.
pub fn version() -> &'static str {
    // SAFETY: dessen_version returns a pointer to a NUL-terminated string
    // literal (DESSEN_RUNNER_VERSION), valid for the whole program.
    let version = unsafe { CStr::from_ptr(dessen_version()) };
    version.to_str().unwrap_or("unknown")
}

/// The strings a [`RawOptions`] points to, kept alive while it is used.
pub struct OptionStrings {
    pub image: CString,
    pub manifest: Option<CString>,
    pub fs_root: Option<CString>,
    pub net_root: Option<CString>,
}

/// One session, closed when dropped.
pub struct Handle {
    session: NonNull<RawSession>,
}

// SAFETY: the session is a C++ object on the heap with no tie to the thread
// that made it (no thread-local state in dessen's runner). Moving it to another
// thread is sound; sharing it is not, so Handle is Send and not Sync. Its one
// process-wide state, the random numbers' seed, is guarded by the crate's
// one-session rule.
unsafe impl Send for Handle {}

fn optional_pointer(text: Option<&CString>) -> *const c_char {
    text.map_or(std::ptr::null(), |text| text.as_ptr())
}

/// Copies `length` bytes at `data`, or nothing when `data` is null.
///
/// # Safety
/// `data`, when not null, must point to `length` readable bytes.
unsafe fn copy_bytes(data: *const u8, length: usize) -> Option<Vec<u8>> {
    if data.is_null() {
        return None;
    }
    // SAFETY: the caller promises `length` readable bytes at `data`.
    Some(unsafe { std::slice::from_raw_parts(data, length) }.to_vec())
}

impl Handle {
    /// Makes and starts a session; `None` when it could not be made at all.
    pub fn open(strings: &OptionStrings, options: &mut RawOptions) -> Option<Handle> {
        options.image = strings.image.as_ptr();
        options.manifest = optional_pointer(strings.manifest.as_ref());
        options.fs_root = optional_pointer(strings.fs_root.as_ref());
        options.net_root = optional_pointer(strings.net_root.as_ref());
        // SAFETY: `options` is a valid dessen_options whose strings are
        // NUL-terminated and alive (borrowed from `strings`) for the call;
        // dessen_open copies them.
        let session = unsafe { dessen_open(options) };
        NonNull::new(session).map(|session| Handle { session })
    }

    /// Paints the heap and stack areas; false when they are outside memory.
    pub fn paint(&mut self, heap_start: u32, heap_length: u32, stack_start: u32) -> bool {
        // SAFETY: the session is alive (owned by self), and dessen_paint
        // checks the areas against the app's memory before writing.
        unsafe { dessen_paint(self.session.as_ptr(), heap_start, heap_length, stack_start) == 0 }
    }

    /// Heap, stack and free bytes, when the session was painted.
    pub fn measure(&mut self) -> Option<(u32, u32, u32)> {
        let (mut heap, mut stack, mut free) = (0, 0, 0);
        // SAFETY: the session is alive, and the three pointers are to locals.
        let done = unsafe {
            dessen_measure(
                self.session.as_ptr(),
                &raw mut heap,
                &raw mut stack,
                &raw mut free,
            )
        };
        (done == 0).then_some((heap, stack, free))
    }

    /// Paints again what the app is not using now: `Some(true)` when the
    /// heap's free blocks were painted too, `Some(false)` when only the
    /// stack was (the free list could not be read), `None` when the session
    /// was never painted.
    pub fn repaint(&mut self) -> Option<bool> {
        // SAFETY: the session is alive; dessen_repaint checks every address
        // it reads or paints against the app's memory.
        match unsafe { dessen_repaint(self.session.as_ptr()) } {
            0 => Some(true),
            1 => Some(false),
            _ => None,
        }
    }

    /// The instructions the app has run so far.
    pub fn instructions(&self) -> u64 {
        // SAFETY: the session is alive.
        unsafe { dessen_instructions(self.session.as_ptr()) }
    }

    /// Runs; false when the run threw (the error says why).
    pub fn run(&mut self) -> bool {
        // SAFETY: the session is alive.
        unsafe { dessen_run(self.session.as_ptr()) == 0 }
    }

    /// Appends events and runs; false when the run threw.
    pub fn events(&mut self, text: &str) -> bool {
        // SAFETY: the session is alive, and `text` points to `text.len()`
        // bytes, which dessen_events copies before it returns.
        unsafe { dessen_events(self.session.as_ptr(), text.as_ptr().cast(), text.len()) == 0 }
    }

    pub fn line_count(&self) -> usize {
        // SAFETY: the session is alive.
        unsafe { dessen_line_count(self.session.as_ptr()) }
    }

    /// The trace line at `index`, its bytes.
    pub fn line(&self, index: usize) -> Option<Vec<u8>> {
        let mut length = 0;
        // SAFETY: the session is alive; dessen_line returns null for an index
        // out of range, else a pointer to `length` bytes in the session that
        // stay valid until the next call on it, and they are copied at once.
        unsafe {
            let data = dessen_line(self.session.as_ptr(), index, &raw mut length);
            copy_bytes(data, length)
        }
    }

    pub fn error(&self) -> Option<Vec<u8>> {
        let mut length = 0;
        // SAFETY: as for `line`: null, or `length` bytes copied at once.
        unsafe {
            let data = dessen_error(self.session.as_ptr(), &raw mut length);
            copy_bytes(data, length)
        }
    }

    /// The state (`WAITING`, `ENDED`, `FAILED`) and the runner's status.
    pub fn state(&self) -> (c_int, i32) {
        let mut status = 0;
        // SAFETY: the session is alive and `status` is a local.
        let state = unsafe { dessen_state(self.session.as_ptr(), &raw mut status) };
        (state, status)
    }

    /// The rect the app gave `back_button` (x, y, width, height), if any.
    pub fn back_button(&self) -> Option<[i32; 4]> {
        let mut rect = [0; 4];
        // SAFETY: the session is alive and `rect` is a local of four i32s,
        // which dessen_back_button writes and nothing else.
        let kept = unsafe { dessen_back_button(self.session.as_ptr(), rect.as_mut_ptr()) };
        (kept == 1).then_some(rect)
    }

    pub fn png(&self) -> Option<Vec<u8>> {
        let mut length = 0;
        // SAFETY: the session is alive and not shared (Handle is not Sync);
        // dessen_png returns null or `length` bytes in the session, copied
        // at once, before any other call on it.
        unsafe {
            let data = dessen_png(self.session.as_ptr(), &raw mut length);
            copy_bytes(data, length)
        }
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: the session came from dessen_open and is closed only here,
        // once.
        unsafe { dessen_close(self.session.as_ptr()) }
    }
}
