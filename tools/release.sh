#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo build --locked --release --bins
for side in left right; do
  python3 tools/uf2.py "target/thumbv7em-none-eabihf/release/ferris-sweep-$side-rmk" "dist/ferris-sweep-$side-rmk.uf2"
done
pkg=dist/package
mkdir -p "$pkg"
cp dist/ferris-sweep-left-rmk.uf2 "$pkg/Ferris-Sweep-RMK-Standard-Left.uf2"
cp dist/ferris-sweep-right-rmk.uf2 "$pkg/Ferris-Sweep-RMK-Standard-Right.uf2"
cd "$pkg"
sha256sum Ferris-Sweep-RMK-Standard-Left.uf2 Ferris-Sweep-RMK-Standard-Right.uf2 > SHA256SUMS
sha256sum -c SHA256SUMS
