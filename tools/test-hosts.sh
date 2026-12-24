#!/bin/sh
# Run on the build host, outside Cargo's embedded test target.
set -eu
cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
for module in host_rules policy; do
  src=vendor/rmk/src/ble/$module.rs
  if [ -n "${1:-}" ]; then cmp "$src" "$1/$src"; fi
  rustc --edition=2024 --test "$src" -o "$tmp/$module"
  "$tmp/$module"
done
