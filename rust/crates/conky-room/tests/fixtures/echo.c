// A program half of the room, written in C with no library: on `take` it sends the body on its
// output `news`, and on `file` it calls the filesystem import of WASI that a C library's `fopen`
// meets. Built by `build.sh`. It answers `conky:room/cell@0.1.0` by hand, in the canonical ABI.

typedef unsigned char u8;
typedef unsigned int u32;

#define IMPORT(module, name) __attribute__((import_module(module), import_name(name)))
#define EXPORT(name) __attribute__((export_name(name)))

// `send: func(port: string, body: list<u8>) -> result<_, string>`; `ret` is twelve bytes: the tag,
// then the error's pointer and length.
IMPORT("conky:room/board@0.1.0", "send")
void board_send(const u8 *port, u32 port_len, const u8 *body, u32 body_len, u32 *ret);

// What a C library meets when it opens a file: the folders the host granted. A room grants none.
IMPORT("wasi:filesystem/preopens@0.2.0", "get-directories")
void get_directories(u32 *ret);

static u8 heap[1 << 18];
static u32 top;

// The canonical ABI's allocator, which the host calls to put a string or a list into memory.
// Nothing is freed: a message is at most a megabyte, and a fixture handles a few.
EXPORT("cabi_realloc")
void *cabi_realloc(void *old, u32 old_size, u32 align, u32 new_size) {
  u32 start = (top + align - 1) & ~(align - 1);
  if (start + new_size > sizeof heap) {
    __builtin_trap();
  }
  top = start + new_size;
  u8 *to = heap + start;
  for (u32 i = 0; i < old_size && i < new_size; i++) {
    to[i] = ((u8 *)old)[i];
  }
  return to;
}

static int is(const u8 *port, u32 len, const char *word) {
  u32 i = 0;
  for (; i < len && word[i]; i++) {
    if (port[i] != (u8)word[i]) {
      return 0;
    }
  }
  return i == len && !word[i];
}

// `take: func(port: string, body: list<u8>, hops: list<hop>) -> result<_, string>`
EXPORT("take")
u32 *take(const u8 *port, u32 port_len, const u8 *body, u32 body_len, const void *hops,
          u32 hops_len) {
  static u32 result[3];
  (void)hops;
  (void)hops_len;
  if (is(port, port_len, "file")) {
    u32 ignored[2];
    get_directories(ignored);
    result[0] = 0;
    return result;
  }
  board_send((const u8 *)"news", 4, body, body_len, result);
  return result;
}
