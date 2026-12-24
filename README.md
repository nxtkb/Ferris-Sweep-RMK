# Sweep RMK

Standalone nRF52840 firmware for the 34-key, direct-pin Ferris Sweep.
The left half is the USB/BLE host keyboard. The right half sends keys to the
left over BLE. No dongle, display, encoder, or trackpad is required.

- Keymap: [nxtkb/zmk-config-4-ferris-sweep at cc8bf89](https://github.com/nxtkb/zmk-config-4-ferris-sweep/blob/cc8bf89a18a3b0067c535bec8b58d5a7d2214b19/config/cradio.keymap)
- Pinout: `cradio` and the nice!nano v2 connector from [nxtkb/zmk at b66b8b4](https://github.com/nxtkb/zmk/tree/b66b8b4e07655d16c01d14bfa06e2f7f6c46025f).
- RMK is pinned to development commit `6c44ea32eafb1774caa389846b1a4d64b6c32c87`.

## Flash and check

1. Keep the original ZMK UF2 pair for rollback. Turn off any old dongle and other
   unpaired RMK split keyboards near the bench while setting up this pair.
2. With a USB data cable, double-tap reset on each board to open its UF2 drive.
   Use `dist/Sweep RMK-right.uf2` on the right and
   `dist/Sweep RMK-left.uf2` on the left.
3. Keep the right half powered and connect the left to the computer via USB.
   The halves pair automatically. Check the base keys, especially right-hand
   `Y P H Backspace N Enter` and both thumbs on each side.
4. Check hold-left-Tab (symbols), hold-right-Tab (navigation), and hold both
   Tabs (functions). Also check `F` tap versus hold, and the mouse layer
   (hold left Tab and press Space; exit with Q or P).
5. With both halves on battery, unplug the left USB cable. In Bluetooth
   settings pair **Sweep RMK**. Do not pair the right half directly.
   Test a key from each half, then sleep/wake and reconnect.

Both images are application-only, starting at `0x26000`. RMK settings use
`0xE8000..0xEC000`, separate from the original nice!nano v2 ZMK settings
partition. No settings-reset UF2 or bootloader update is needed for the
initial test. Roll back by flashing the matching pair of original ZMK images.

## Behavior notes

- Mac, Windows, numbers/navigation, symbols, functions, and mouse layers
  keep the original layout. Hold-taps use 200 ms, permissive hold and the
  150-ms quick-tap/prior-idle settings. Timing and mouse acceleration are
  implemented by RMK, not byte-for-byte reproductions of ZMK's algorithms.
- Five host BLE profiles, clear-current-profile, USB/BLE toggle, multimedia,
  and brightness controls keep the original physical positions. LE 1M is
  requested for the computer link.
- Left Tab + G types battery percentages as `l=78 r=92` in a US-layout text
  field, with `-` for an unavailable reading. Both halves also report battery
  status through RMK's BLE battery service.
- The original Studio unlock key is replaced by Rynk's unlock workflow. In a
  [compatible Rynk client](https://rmk.rs/main/docs/features/rynk) start the unlock
  operation and hold the same physical chord: both Tabs and K. Ordinary
  typing does not require a client.
- Both Tabs + comma is unassigned. User16 remains available for custom bindings.
- Left Tab + B still opens the left bootloader. To enter the right bootloader,
  double-tap its reset, or hold its physical Enter key while resetting
  (Bootmagic). Right Tab + Enter is disabled so it cannot reboot the left half.

## Build

Use Rust with the `thumbv7em-none-eabihf` target and put `arm-none-eabi-gcc`
on PATH. The packer and static port checker require Python 3.11 or later.

```sh
cargo build --release --locked --bins
python3 tools/uf2.py target/thumbv7em-none-eabihf/release/ferris-sweep-left-rmk "dist/Sweep RMK-left.uf2"
python3 tools/uf2.py target/thumbv7em-none-eabihf/release/ferris-sweep-right-rmk "dist/Sweep RMK-right.uf2"
(cd dist && shasum -a 256 -c *.sha256)
python3 tools/verify_port.py /path/to/cradio.keymap /path/to/cradio.dtsi /path/to/nice_nano/arduino_pro_micro_pins.dtsi
```

## Standard 0.0.2 — NXTKB host profiles

This build adds USB and five BLE slots with up to three simultaneous BLE links.
Back up the keymap first. Update both halves as a matching pair. BT2–BT5
now have independent local addresses and may need to be paired again.
Do not erase storage as part of a routine upgrade.

The left half implements the same routing, OS hint and default-layer protocol
as Sweep Pro. A desktop NXTKB session identifies its own USB host or a unique
BLE peer. GAP names provide additional hints. Unknown slots use macOS.
Mac and iOS use L0, Windows, Linux and Android use L1. Both Tabs + I
overrides the base for the current session. Standard stores slot hints and
USB preference in RMK user slot 0x48, separately from bonds and keymaps.

Run `sh tools/test-hosts.sh` to check routing and layer rules. Pass the path
of a Sweep Pro checkout as the optional argument to also check that the
vendored policy modules are identical.
