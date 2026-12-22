// The C interface of dessen_runtime.h over dessen::Session, configured for the
// screen tests: every argument of every draw call, the trace kept rather than
// printed, and, with pictures, FreeInk's framebuffer.
// The paint and measure follow the runner's DESSEN_PAINT (host/main.cpp); the
// repaint is dsn's own, for a peak per step.
#include "dessen_runtime.h"

#include <cstdlib>
#include <cstring>
#include <ctime>
#include <exception>
#include <memory>
#include <new>
#include <string>
#include <utility>
#include <vector>

#include "Session.h"
#include "Version.h"

namespace {

// The byte the runner paints with (host/main.cpp).
constexpr uint8_t kPaint = 0xa5;
// The stack pointer: x2.
constexpr int kStackPointer = 2;
// A free block's node in dessen's heap: its size, then the next free block.
constexpr uint32_t kNode = 8;

const char* orEmpty(const char* text) { return text ? text : ""; }

uint32_t word(const uint8_t* memory, uint32_t address) {
  return memory[address] | memory[address + 1] << 8 | memory[address + 2] << 16 |
         static_cast<uint32_t>(memory[address + 3]) << 24;
}

// Paints the free blocks of the heap arena [start, start + length), past each
// block's node; the list's head is the word at start + length. False, and
// nothing painted, when the list is not one dessen's heap keeps: blocks in
// address order, inside the arena, whole nodes.
bool repaintFreeBlocks(uint8_t* memory, uint32_t start, uint32_t length) {
  const uint32_t end = start + length;
  std::vector<std::pair<uint32_t, uint32_t>> blocks;
  uint32_t floor = start;
  for (uint32_t block = word(memory, end); block != 0; block = word(memory, block + 4)) {
    const uint32_t size = word(memory, block);
    if (block < floor || block % kNode || size < kNode || size % kNode || size > end - block) return false;
    blocks.emplace_back(block, size);
    floor = block + size;
  }
  for (const auto& [block, size] : blocks) memset(memory + block + kNode, kPaint, size - kNode);
  return true;
}

}  // namespace

struct dessen_session {
  std::unique_ptr<dessen::Session> session;
  int startCode = 0;
  std::string failure;  // a C++ exception's text: it overrides the session's error
  std::vector<uint8_t> png;
  bool painted = false;
  uint32_t heapStart = 0, heapLength = 0, stackStart = 0;
};

extern "C" {

const char* dessen_version(void) { return DESSEN_RUNNER_VERSION; }

dessen_session* dessen_open(const dessen_options* options) {
  if (!options || !options->image) return nullptr;
  try {
    dessen::RunConfig config;
    config.image = options->image;
    config.manifest = orEmpty(options->manifest);
    config.fsRoot = orEmpty(options->fs_root);
    config.netRoot = orEmpty(options->net_root);
    config.now = options->now < 0 ? -1 : static_cast<long long>(options->now);
    config.seed = options->seed;
    config.width = options->width, config.height = options->height;
    config.hasTouch = options->has_touch != 0, config.hasButtons = options->has_buttons != 0;
    config.psram = options->has_psram != 0;
    config.covers = options->covers != 0;
    config.detail = true, config.snapshot = options->pictures != 0, config.echo = false;
    // The fixed world every run gets: the same zone on every machine.
    setenv("TZ", "UTC", 1);
    tzset();
    auto handle = std::make_unique<dessen_session>();
    handle->session = std::make_unique<dessen::Session>(config);
    handle->startCode = handle->session->start();
    return handle.release();
  } catch (...) {
    return nullptr;
  }
}

void dessen_close(dessen_session* session) { delete session; }

int dessen_paint(dessen_session* session, uint32_t heapStart, uint32_t heapLength, uint32_t stackStart) {
  if (!session || session->startCode) return -1;
  const uint32_t top = session->session->host().vm().mem_size;
  if (heapStart > top || heapLength > top - heapStart || stackStart > top) return -1;
  uint8_t* memory = session->session->memory();
  memset(memory + heapStart, kPaint, heapLength);
  memset(memory + stackStart, kPaint, top - stackStart);
  session->painted = true;
  session->heapStart = heapStart, session->heapLength = heapLength, session->stackStart = stackStart;
  return 0;
}

int dessen_measure(dessen_session* session, uint32_t* heap, uint32_t* stack, uint32_t* freeBytes) {
  if (!session || !session->painted || !heap || !stack || !freeBytes) return -1;
  const uint8_t* memory = session->session->memory();
  const uint32_t top = session->session->host().vm().mem_size;
  uint32_t heapTop = session->heapStart + session->heapLength;
  while (heapTop > session->heapStart && memory[heapTop - 1] == kPaint) --heapTop;
  uint32_t stackLow = session->stackStart;
  while (stackLow < top && memory[stackLow] == kPaint) ++stackLow;
  *heap = heapTop - session->heapStart;
  *stack = top - stackLow;
  *freeBytes = stackLow - session->stackStart;
  return 0;
}

int dessen_repaint(dessen_session* session) {
  if (!session || !session->painted) return -1;
  uint8_t* memory = session->session->memory();
  const auto& vm = session->session->host().vm();
  const uint32_t top = vm.mem_size;
  const uint32_t stackPointer = vm.x[kStackPointer];
  if (session->stackStart < stackPointer && stackPointer <= top)
    memset(memory + session->stackStart, kPaint, stackPointer - session->stackStart);
  const uint32_t start = session->heapStart, length = session->heapLength;
  // The state's 16 bytes after the arena, and the arena whole node units.
  if (length == 0) return 0;
  if (length % kNode || start % kNode || length + 16 > top - start) return 1;
  return repaintFreeBlocks(memory, start, length) ? 0 : 1;
}

uint64_t dessen_instructions(const dessen_session* session) {
  return session && !session->startCode ? session->session->host().vm().icount : 0;
}

int dessen_run(dessen_session* session) {
  if (!session) return -1;
  if (session->startCode) return 0;
  try {
    session->session->run();
    return 0;
  } catch (const std::exception& error) {
    session->failure = std::string("the run threw: ") + error.what();
  } catch (...) {
    session->failure = "the run threw";
  }
  return -1;
}

int dessen_events(dessen_session* session, const char* text, size_t length) {
  if (!session || (!text && length)) return -1;
  try {
    session->session->input.append(std::string(text ? text : "", length));
  } catch (...) {
    session->failure = "out of memory";
    return -1;
  }
  return dessen_run(session);
}

size_t dessen_line_count(const dessen_session* session) { return session ? session->session->lines().size() : 0; }

const char* dessen_line(const dessen_session* session, size_t index, size_t* length) {
  if (!session || !length || index >= session->session->lines().size()) return nullptr;
  const std::string& line = session->session->lines()[index];
  *length = line.size();
  return line.data();
}

const char* dessen_error(const dessen_session* session, size_t* length) {
  if (!session || !length) return nullptr;
  const std::string& text = session->failure.empty() ? session->session->error() : session->failure;
  if (text.empty()) return nullptr;
  *length = text.size();
  return text.data();
}

int dessen_state(const dessen_session* session, int32_t* status) {
  if (!session || !status) return -1;
  if (session->startCode) return *status = session->startCode, DESSEN_FAILED;
  *status = session->session->status();
  return session->session->ended() ? DESSEN_ENDED : DESSEN_WAITING;
}

int dessen_back_button(const dessen_session* session, int32_t rect[4]) {
  if (!session || !rect || session->startCode) return 0;
  const freeink::ui::Rect& back = session->session->backButton();
  if (back.empty()) return 0;
  rect[0] = back.x, rect[1] = back.y, rect[2] = back.width, rect[3] = back.height;
  return 1;
}

const uint8_t* dessen_png(dessen_session* session, size_t* length) {
  if (!session || !length) return nullptr;
  try {
    session->png = session->session->png();
  } catch (...) {
    session->png.clear();
  }
  if (session->png.empty()) return nullptr;
  *length = session->png.size();
  return session->png.data();
}

}  // extern "C"
