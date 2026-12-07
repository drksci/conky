#!/bin/sh
# Rebuilds echo-c.wasm, a program half of the room written in C, from echo.c.
#
# Run from anywhere: sh build.sh. It needs clang with the wasm32 target, wasm-ld and wasm-tools,
# which are developer tools and not dependencies of any crate. wasm-tools is installed with
#   cargo install wasm-tools --locked
#
# Built on 7 December 2026 with:
#   Ubuntu clang version 18.1.3 (1ubuntu1)    (/usr/bin/clang)
#   Ubuntu LLD 18.1.3                          (/usr/bin/wasm-ld)
#   wasm-tools 1.264.0
#
# No C library is used: the WASI SDK could not be fetched where this was built, so echo.c is
# freestanding and declares by hand the one WASI import a C library's fopen would meet. The
# component is the same shape a real toolchain gives: core module, canonical ABI, an allocator
# export, and a WASI-named import the room traps.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# The world is the room's own interface, copied from the crate, beside the fixture's world.
mkdir -p "$work/wit/deps/room" "$work/wit/deps/wasi-filesystem"
cp "$here/wit/world.wit" "$work/wit/world.wit"
cp "$here/wit/deps/wasi-filesystem/preopens.wit" "$work/wit/deps/wasi-filesystem/preopens.wit"
cp "$here/../../wit/room.wit" "$work/wit/deps/room/room.wit"

/usr/bin/clang --target=wasm32 -nostdlib -O2 -fno-builtin -c "$here/echo.c" -o "$work/echo.o"
/usr/bin/wasm-ld --no-entry -o "$work/core.wasm" "$work/echo.o"
wasm-tools component embed "$work/wit" --world echo-c "$work/core.wasm" -o "$work/embedded.wasm"
wasm-tools component new "$work/embedded.wasm" -o "$here/echo-c.wasm"

wasm-tools validate "$here/echo-c.wasm"
ls -l "$here/echo-c.wasm"
printf 'sha256:%s\n' "$(sha256sum "$here/echo-c.wasm" | cut -d' ' -f1)"
