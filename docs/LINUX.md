# Lyra on Plasma Wayland

The x86-64 OrionOS Arch Workstation installer bundles Lyra and sets
Super+Shift+Space as the default dictation shortcut in Plasma. For a
standalone installation, download the `.pkg.tar.zst` package and its `.sha256`
file from the [latest release](https://github.com/OrionAISystems/Lyra-Releases/releases/latest),
verify the checksum and install the package with `sudo pacman -U`. To build
from source instead, use the Arch packages below. Run Lyra from a logged-in
Plasma Wayland session. Cloud transcription requires an unlocked Secret
Service provider, such as KWallet with its Secret Service interface enabled.

```bash
sudo pacman -S --needed base-devel rustup nodejs npm webkit2gtk-4.1 libayatana-appindicator librsvg alsa-lib pipewire-alsa dbus wl-clipboard
npm ci
npm run build
cargo build --release --locked --manifest-path src-tauri/Cargo.toml --features tauri/custom-protocol
sudo install -Dm755 src-tauri/target/release/lyra /usr/local/bin/lyra
sudo install -Dm644 src-tauri/linux/com.orionaisystems.lyra.desktop /usr/local/share/applications/com.orionaisystems.lyra.desktop
sudo install -Dm644 src-tauri/icons/icon.png /usr/local/share/icons/hicolor/512x512/apps/com.orionaisystems.lyra.png
lyra
```

Use the microphone button or the tray's Start / stop dictation action. For
standalone builds, bind `/usr/local/bin/lyra --dictate` in Plasma Shortcuts.
Lyra copies final text for manual paste. The floating bar is off by default.
Show it in Appearance and use Plasma Window Rules to position it.
Windows-style automatic insertion, caret context, and protected
History and Scratchpad are unavailable on this build.

On an AVX2/FMA-capable x86-64 CPU, Audio & Engine offers the pinned Linux CPU
runtime. Approve runtime and model setup separately. The Linux runtime uses
the same NeMo C ABI and model pins as Windows, with a separate verified
archive and installation directory. The Windows updater feed remains
Windows-specific. Arch packages are updated with pacman.

To qualify on OrionOS, verify microphone selection and level, complete a
local-only dictation with a reviewed audio sample, paste into another app,
and repeat via the Plasma shortcut. Verify cancellation leaves the clipboard
unchanged. Exercise Secret Service only if cloud routing is needed.

## Verification on December 1, 2026

Linux build and automated tests passed under Ubuntu 24.04 in WSL. Lyra also
launched on a disposable Arch Workstation VM overlay in a Plasma Wayland
session. The `--dictate` command started and stopped capture from a virtual
PipeWire source, and the UI transitioned through Listening. Local recognition with the pinned
runtime, a physical microphone, and end-to-end text delivery remain to verify.
