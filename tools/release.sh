#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo build --locked --release --bins
for side in left right; do
  python3 tools/uf2.py "target/thumbv7em-none-eabihf/release/ferris-sweep-$side-rmk" "dist/Sweep RMK-$side.uf2"
done
pkg=dist/package
mkdir -p "$pkg"
cp "dist/Sweep RMK-left.uf2" "$pkg/Sweep-RMK-Standard-Left.uf2"
cp "dist/Sweep RMK-right.uf2" "$pkg/Sweep-RMK-Standard-Right.uf2"
cd "$pkg"
sha256sum Sweep-RMK-Standard-Left.uf2 Sweep-RMK-Standard-Right.uf2 > SHA256SUMS
sha256sum -c SHA256SUMS
