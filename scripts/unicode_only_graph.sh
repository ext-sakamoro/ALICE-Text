#!/usr/bin/env bash
# Without the `codec` feature the crate is the Unicode text layer alone: its normal dependency graph for
# wasm32 is the crate itself, so a program for the web takes no C build script, no compressor and no
# allocator from it. Lists every package of that graph and fails when any other package is in it; a
# listing of 0 packages compared nothing and fails too.
set -euo pipefail
cd "$(dirname "$0")/.."

pkgs=$(cargo tree --no-default-features --target wasm32-unknown-unknown -e normal,build \
  --prefix none --format '{p}' | awk '{print $1}' | sort -u)
n=$(printf '%s\n' "$pkgs" | grep -c . || true)
if [ "$n" -eq 0 ]; then
  echo "cargo tree listed no packages: the check compared nothing" >&2
  exit 1
fi
others=$(printf '%s\n' "$pkgs" | grep -vx 'alice-text' || true)
if [ -n "$others" ]; then
  echo "the Unicode-only build of alice-text pulls in other packages:" >&2
  printf '%s\n' "$others" >&2
  exit 1
fi
echo "Unicode-only graph: checked $n package(s), alice-text alone"
