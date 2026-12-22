// A C interface over dessen::Session (dessen's host/Session.h), so dsn (Rust)
// runs a dessen app in its own process: src/runtime/ffi.rs is its one caller.
//
// Ownership: a session is made by dessen_open and freed by dessen_close, and by
// nothing else. Every pointer a function returns points into the session (or,
// for dessen_version, into static storage) and stays valid until the next call
// that takes the same session; copy what you keep. Use the length a function
// gives with a string, not a terminating NUL.
//
// Not thread-safe, and not reentrant across sessions: dessen keeps the random
// numbers' state in one variable of the process (host/Session.cpp), so at most
// one session may be alive at a time. dessen_open also sets TZ=UTC for the
// whole process, so every run reads the same clock.
#pragma once
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct dessen_session dessen_session;

typedef struct dessen_options {
  const char* image;     // the app's .bin; required
  const char* manifest;  // NULL or "": a manifest.json beside the image, if any
  const char* fs_root;   // NULL or "": no storage
  const char* net_root;  // NULL or "": no network fixtures
  int64_t now;           // the clock, stopped; negative: DESSEN_NOW or the real clock
  uint32_t seed;         // 0: the OS's randomness; else the binding's xorshift
  int16_t width, height; // the panel's safe area
  uint8_t has_touch, has_buttons;
  uint8_t has_psram;  // 1: the board has PSRAM, as an app that requires "psram" needs
  // 1: draw through FreeInk's framebuffer with its fonts (pictures, real text
  // metrics, as the screen tests draw); 0: the plain runner's 8x16 text metrics, no
  // pictures (as `dessen app.bin` without DESSEN_SNAPSHOT).
  uint8_t pictures;
  // 1: dsn_book_cover answers with a stand-in cover for every book; 0: no covers.
  uint8_t covers;
} dessen_options;

enum { DESSEN_WAITING = 0, DESSEN_ENDED = 1, DESSEN_FAILED = 2 };

// The runner's version, as `dessen --version` prints it after "dessen ".
const char* dessen_version(void);

// Makes a session and starts it: loads the image and checks the manifest, but
// runs nothing yet (dessen_run does), so a caller can dessen_paint first.
// NULL when the session could not be made at all (no image path, out of
// memory); a session whose start failed is returned, in state DESSEN_FAILED.
dessen_session* dessen_open(const dessen_options* options);
void dessen_close(dessen_session* session);

// Fills the heap arena [heap_start, heap_start + heap_length) and the stack
// area [stack_start, top of memory) with a pattern, as the runner's
// DESSEN_PAINT does. 0, or -1 when the areas are outside the app's memory or
// the session failed to start.
int dessen_paint(dessen_session* session, uint32_t heap_start, uint32_t heap_length, uint32_t stack_start);
// How far the app wrote into the painted areas (the runner's MEASURE line).
// 0, or -1 when nothing was painted.
int dessen_measure(dessen_session* session, uint32_t* heap, uint32_t* stack, uint32_t* free_bytes);
// Paints again what the app is not using now, so the next dessen_measure says
// how far the app wrote since this call: the stack below its stack pointer,
// and the heap's free blocks past their node. The free list is read from the
// 16 bytes after the painted arena, where dessen's `Heap` (sdk/rust/src/heap.rs,
// repr(C)) keeps its head. 0; 1 when the free list could not be read (only
// the stack was painted again); -1 when nothing was painted.
int dessen_repaint(dessen_session* session);
// The instructions the app has run since the session opened.
uint64_t dessen_instructions(const dessen_session* session);

// Runs until the app waits for an event it does not have, or ends. Nothing
// when the session failed to start. 0, or -1 when the run threw.
int dessen_run(dessen_session* session);
// Appends event text (the runner's format: c b p n, ^ v < >, t<x>,<y>;, a line
// for a text prompt) and runs. 0, or -1 when the run threw.
int dessen_events(dessen_session* session, const char* text, size_t length);

// Every trace line since the session opened: how many, and one by index.
size_t dessen_line_count(const dessen_session* session);
const char* dessen_line(const dessen_session* session, size_t index, size_t* length);
// Why the start failed, where the app faulted, or why a call threw; NULL when
// there is nothing to say.
const char* dessen_error(const dessen_session* session, size_t* length);
// DESSEN_WAITING, DESSEN_ENDED or DESSEN_FAILED, and the runner's status.
int dessen_state(const dessen_session* session, int32_t* status);

// The rect the app gave back_button, where a tap is Back: 1 with it in
// rect (x, y, width, height, panel pixels), or 0 when the app keeps none.
int dessen_back_button(const dessen_session* session, int32_t rect[4]);

// The last refreshed frame as a PNG (a 1-bit gray picture, a set bit white);
// NULL when nothing was refreshed or the session draws no pictures.
const uint8_t* dessen_png(dessen_session* session, size_t* length);

#ifdef __cplusplus
}
#endif
