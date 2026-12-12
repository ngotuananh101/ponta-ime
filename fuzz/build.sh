#!/usr/bin/env bash
# Compile the development-only Rust static library with LLVM edge counters,
# then link the selected entry points against the host Clang compiler-rt.
set -euo pipefail
root=$(cd -- "$(dirname -- "$0")" && pwd)
toolchain=${PONTA_FUZZ_TOOLCHAIN:-nightly}
clang=${CXX:-clang++}
# `rustup run`, unlike a bare toolchain override, does not install a missing toolchain.
version=$(rustup run "$toolchain" rustc --version)
if [[ "$version" != 'rustc 1.102.0-nightly (4d56d8a17 2026-12-09)' ]]; then
    printf 'Expected the recorded fuzz compiler, found %s\n' "$version" >&2
    exit 1
fi
export CARGO_TARGET_DIR="$root/target"
export RUSTFLAGS='-Zsanitizer=address -Zexternal-clangrt -Cpasses=sancov-module -Cllvm-args=--sanitizer-coverage-level=3 -Cllvm-args=--sanitizer-coverage-inline-8bit-counters -Cllvm-args=--sanitizer-coverage-pc-table -Cllvm-args=--sanitizer-coverage-trace-compares -Cforce-frame-pointers=yes -Clink-dead-code'
rustup run "$toolchain" cargo build --manifest-path "$root/Cargo.toml" --locked --offline --release
for target in telex vni unicode mixed; do
    case "$target" in telex) id=0;; vni) id=1;; unicode) id=2;; mixed) id=3;; esac
    "$clang" -std=c++17 -g -O1 -fsanitize=fuzzer,address -DPONTA_TARGET="$id" \
        "$root/entry.cc" "$CARGO_TARGET_DIR/release/libponta_fuzz.a" -ldl -lpthread -lm \
        -o "$CARGO_TARGET_DIR/$target"
done
