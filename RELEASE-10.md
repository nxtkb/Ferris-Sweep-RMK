Ferris Sweep RMK Standard · 34 keys · compatible nRF52840 controllers only. Do not use on Sweep Pro, ZMK or other boards.

**Before upgrading from v0.0.8 or earlier, make sure your NXTKB Desktop build supports binding the two halves.** This firmware requires fixed pairing. An unbound right half cannot send keystrokes until you bind it. Existing v0.0.9 bindings are retained.

- The left half reports binding and identity verification over USB and Bluetooth to supported NXTKB Desktop builds. Reading status does not change the pairing.
- Back up your layout. Connect both halves of this keyboard with USB data cables, select Sweep RMK in NXTKB Desktop and check for updates. Keep both cables connected through verification.
- For a first binding, open Keyboard diagnostics, click the status between the two halves and confirm pairing. This restarts both halves. Do not clear host Bluetooth pairings.
- Manual installation: verify SHA256SUMS and flash the right UF2 to the right half first, then the left UF2 to the left half. Do not erase settings.

Build, package and simulated UI tests passed. Physical testing of this release is pending. GitHub's automatic source archives refer to the repository snapshot and do not contain the exact firmware build sources.

仅适用于 Ferris Sweep RMK Standard 34 键版。请勿刷入 Sweep Pro 或 ZMK 键盘。

**从 v0.0.8 或更早版本升级前，请先确认 NXTKB 桌面版支持左右手绑定。** 首次升级后需要绑定一次，否则右手无法输入。v0.0.9 已保存的绑定可继续使用。

新版支持通过蓝牙或 USB 查看左右手绑定状态。请先备份键位，用两根 USB 数据线连接同一把键盘的左右手，在「自动更新」中选择 Sweep RMK 并检查更新。保持连接直到验证完成。如需首次绑定，请进入「键盘检测」，点击左右手之间的状态，绑定并等待两侧重启。无需清除电脑或手机配对。
