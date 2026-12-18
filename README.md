# Lyra — local-first voice dictation

Lyra is a free, open-source desktop dictation and speech-to-text app for
Windows. Speak using a global shortcut or the floating microphone bar and
Lyra turns your voice into text in the application you were using. Local
recognition uses NVIDIA Parakeet by default, and an NVIDIA GPU is optional.
An Arch Linux package is also available for Plasma Wayland.

[Download Lyra for Windows or Arch Linux](https://github.com/OrionAISystems/Lyra-Releases/releases/latest) · [Release history](CHANGELOG.md) · [Installation and configuration](docs/SETUP.md)

![Lyra Home screen with the microphone control and ready-to-dictate status](docs/design/lyra-home.png)

## Features

- Local speech recognition with Parakeet, optional English Nemotron streaming, and optional OpenAI fallback.
- A floating dictation bar, tray controls and configurable push-to-talk or toggle shortcuts.
- Automatic text insertion on Windows, with vocabulary, corrections, snippets and application profiles.
- Optional local transcript History, Scratchpad and metadata-only usage insights.
- CPU, CUDA and Vulkan runtime choices on Windows, with separately approved runtime and model downloads.
- Light, dark and seasonal appearance options.

![Lyra Dictation settings showing configurable shortcuts and capture behavior](docs/design/lyra-dictation.png)

Screenshots show the application UI in its browser preview with example data.

## Download and setup

Get the [latest stable release](https://github.com/OrionAISystems/Lyra-Releases/releases/latest).

- **Windows x64:** download and run the `Lyra_*_x64-setup.exe` installer. Allow approximately 2 GB of free disk space during setup, 8 GB of RAM and a modern four-core CPU. Open Audio & Engine to select and install the local runtime and model.
- **Arch Linux x86-64:** download the `.pkg.tar.zst` package and its `.sha256` file. Verify the checksum and install with `pacman -U`. See the [Plasma Wayland setup guide](docs/LINUX.md) for requirements and feature coverage. Linux delivers text through the clipboard.

Windows updates are verified using Tauri updater signatures. The installer may
still prompt for Windows trust because Authenticode signing is optional. Native
runtime and model downloads are separate from the installer.

## Privacy

Lyra keeps microphone audio in memory and never saves recordings. With Local
Only selected, speech recognition runs on your device. With the default
local-first cloud-fallback route, Lyra automatically sends audio to OpenAI after
local recognition fails if you have configured an OpenAI credential. Windows
stores that credential in Credential Manager. Transcript History starts off,
and Scratchpad saves text only after a deliberate capture or promotion.

The standalone app works independently of Orion's gateway and UI package.
See the [setup and privacy policy](docs/SETUP.md) for details.

## Project status

See the [latest release](https://github.com/OrionAISystems/Lyra-Releases/releases/latest),
[changelog](CHANGELOG.md), and [build stage](BUILD-STAGE.md) for current coverage
and remaining hardware acceptance. Source and documentation are MIT-licensed.
See [LICENSE](LICENSE), [third-party notices](THIRD_PARTY_NOTICES.md),
[contributing](CONTRIBUTING.md), [security reporting](SECURITY.md) and
[source publication](docs/OPEN-SOURCE.md).

## Stack

- Tauri 2 desktop shell and tray
- Rust session, audio, routing, native Windows interaction, secure credential, and runtime layers
- React 19 + Vite + TypeScript settings/bar UI
- Native NeMo-Speech.cpp C ABI loaded from an app-local pinned runtime
- `cpal` for Windows-compatible microphone capture

## Development

For OrionOS Arch Workstation, see [the Plasma Wayland build and feature coverage](docs/LINUX.md).

```powershell
npm install
npm run typecheck
npm test
npm run build
npm run tauri:dev
```

Read [docs/SETUP.md](docs/SETUP.md) before installing the native runtime or model. Those downloads require separate user approval and are never part of `npm install` or the Git repository.

The core local checks are:

```powershell
npm run typecheck
npm test
npm run build
npm run test:updater-fixture
npm run test:themes-fixture
npm run verify:version
npm run verify:changelog
npm run verify:release-config
npm run verify:themes
cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check
cargo check --release --locked --manifest-path src-tauri/Cargo.toml
cargo test --release --locked --manifest-path src-tauri/Cargo.toml --features regression-bench
```

Verify the signed theme channel while confirming the expected stable release
(replace `X.Y.Z` with the release version):

```powershell
npm run verify:public-themes -- --latest-version X.Y.Z
```

Verify the public app and artwork feeds without credentials:

```powershell
npm run verify:public-release -- --version X.Y.Z
```

The durable manual evidence sheet is [docs/ACCEPTANCE-V0.4.md](docs/ACCEPTANCE-V0.4.md). Hardware and installed-updater cases stay explicitly separate from automated tests.

The v0.5.0 scope and review gate are in [PLAN.md](PLAN.md); local build and hands-on results belong in [docs/ACCEPTANCE-V0.5.md](docs/ACCEPTANCE-V0.5.md).

Official application releases are built from the source repository to the release-only [`OrionAISystems/Lyra-Releases`](https://github.com/OrionAISystems/Lyra-Releases) repository. Installed clients use its public signed `latest.json` feed and do not need GitHub credentials.

To build the local installer after configuring updater signing, run `npm run tauri:build`. Authenticode signing is optional, so local and early release installers may be unsigned by Windows. The debug output under `src-tauri/target/debug` is left intact for development; release output is written under `src-tauri/target/release`.

## Architecture and roadmap

The developer [transcription regression benchmark](benchmarks/transcription/README.md) replays labeled audio fixtures through the existing local pipeline, measures accuracy/timing, and compares approved baselines. It is an opt-in developer tool excluded from normal app builds and installer release assets.

- [ARCHITECTURE.md](ARCHITECTURE.md) describes boundaries and data flow.
- [BUILD-STAGE.md](BUILD-STAGE.md) records what is complete, what is hardware-gated, and the next vertical slices.
- [docs/MODELS.md](docs/MODELS.md) records pinned runtime/model sources, checksums, licenses, and storage policy.
- [docs/RELEASES.md](docs/RELEASES.md) records the tag, signing, cross-repository publication, and update-feed contract.
- [docs/THEMES.md](docs/THEMES.md) records the signed seasonal catalog, authoring format, publication workflow, and validation limits.
- [docs/engineering/commits.md](docs/engineering/commits.md) defines commit subjects, types, message bodies, and commit boundaries.
- [docs/engineering/pull-requests.md](docs/engineering/pull-requests.md) guides branch-level PR titles, descriptions, validation, and risks.
- [CHANGELOG.md](CHANGELOG.md) records the canonical per-version changes and is mirrored to the public [Lyra-Releases changelog](https://github.com/OrionAISystems/Lyra-Releases/blob/main/CHANGELOG.md).

The v1 scope is Windows x64, local-first dictation, optional English streaming recognition, optional OpenAI fallback, secure target-aware injection, independent metadata-only Insights, optional local transcript History, and intentional Scratchpad entries. Arch Linux has separate [platform coverage](docs/LINUX.md). Mobile/macOS, accounts, teams, rewriting, editor extensions, and persistent developer context remain future phases.
