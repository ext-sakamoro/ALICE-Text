#!/usr/bin/env bash
# mimalloc is the CLI's opt-in allocator: a program that links alice-text with its default features must not
# build the mimalloc C library. Lists the default-feature graph (every target, normal and build edges) and
# fails when libmimalloc-sys is in it; then lists the graph with `--features mimalloc` and fails when it is
# absent there (the feature no longer reaches the dependency). A listing of 0 packages compared nothing and fails.
set -euo pipefail
cd "$(dirname "$0")/.."

list() {
  cargo tree "$@" --target all -e normal,build --prefix none --format '{p}' | awk '{print $1}' | sort -u
}
default_pkgs=$(list)
opt_pkgs=$(list --features mimalloc)
nd=$(printf '%s\n' "$default_pkgs" | grep -c . || true)
no=$(printf '%s\n' "$opt_pkgs" | grep -c . || true)
if [ "$nd" -eq 0 ] || [ "$no" -eq 0 ]; then
  echo "cargo tree listed no packages ($nd default, $no with mimalloc): the check compared nothing" >&2
  exit 1
fi
if printf '%s\n' "$default_pkgs" | grep -qx 'libmimalloc-sys'; then
  echo "libmimalloc-sys is in the default-feature graph:" >&2
  cargo tree --target all -e normal,build -i libmimalloc-sys >&2
  exit 1
fi
if ! printf '%s\n' "$opt_pkgs" | grep -qx 'libmimalloc-sys'; then
  echo "--features mimalloc does not bring libmimalloc-sys: the CLI's allocator lost its dependency" >&2
  exit 1
fi
echo "mimalloc opt-in: absent from $nd default packages, present among $no with --features mimalloc"
