# 0001: Stack and architecture

**Status**: In Progress
**Date**: 2026-08-29
**Feature**: [Stack & architecture](../scope/scope.md#1-stack--architecture--needs-a-decision)
**Build approach**: Tracer Bullet (prove the whole hotkey to inserted text pipeline end to end before thickening any one part of it)

## Summary

Echoflow is a free, open source, local first voice dictation widget for macOS, Windows, and Linux: hold a hotkey anywhere, speak, and get on device transcription inserted at the cursor, with no network calls. This spec picks the app shell, the local speech to text engine, the hotkey and text injection approach per OS, the module boundaries, and scaffolds a project that boots and builds on all three platforms. It does not design the local data model (spec 3), the UI component system (spec 4), or the specific local translation model (deferred to the Translation slice's own spec).

## Requirements

- AC-1: The stack (app shell/runtime, local speech to text engine, hotkey/text injection approach per OS) is recorded in this spec.
- AC-2: An empty scaffold boots on macOS, Windows, and Linux dev machines.
- AC-3: The scaffold passes both `cargo build --workspace` (fast check, all crates) and `tauri build` (the real bundle, including the frontend) on all three platforms, verified by a CI build matrix.
- AC-4: No network calls are made by the scaffold or the speech to text pipeline (the project's local first requirement carried down into this decision).
- AC-5: Every chosen dependency, crate, and model carries a permissive, redistributable license compatible with an open source project (no cloud only or non commercial restricted components in the core pipeline).

## Options considered

**1. Tauri (Rust) + whisper-rs + global-hotkey + enigo — chosen.**
Fits: one language across the whole app, small binaries, native performance, mature crates cover every hard requirement (shell, hotkey, injection, local STT), permissive licenses throughout.
Loses on: Rust has a steeper learning curve and slower initial iteration than a scripting stack.

**2. Electron (Node/TypeScript) + a whisper.cpp addon + robotjs/nut.js for hotkeys and injection.**
Fits: huge ecosystem, fast UI iteration, easier hiring.
Loses on: bundles Chromium and Node (well over 100MB installs), which works against the "local, private, minimal" positioning; native hotkey/injection addons in this ecosystem are less mature and less actively maintained than the Rust equivalents; also runs against the engineer's stated Rust preference.

**3. Native per OS (Swift on macOS, C#/.NET on Windows, GTK or Qt on Linux) sharing a common local STT engine.**
Fits: the best possible native integration and performance on each platform.
Loses on: triples the maintenance surface, three codebases and three UI systems, for a small open source project; far more effort than the Tracer Bullet approach calls for.

**4. Flutter Desktop (Dart) + FFI into whisper.cpp.**
Fits: a single codebase with a capable cross platform UI toolkit.
Loses on: global hotkey and OS level text injection support on desktop Flutter is thin and immature, precisely the two hardest capabilities this app needs; would end up requiring native platform channels anyway, giving up Flutter's main advantage.

## Decision

**Chosen option**: Tauri 2 (Rust core, lightweight webview frontend) with `global-hotkey` for system wide hotkeys, `enigo` for cross platform text injection, and `whisper-rs` (bindings to whisper.cpp) for local speech to text, GPU backends enabled where available with a CPU fallback.

**Implementation skills**: none installed yet in this project; `/audit` (spec 2, Coding standards & tooling) is where any relevant community skill gets recorded once the scaffold exists.

### Proposed stack

| Layer | Choice | Version / source | Reason |
|---|---|---|---|
| Architecture pattern | Native desktop app, Cargo workspace of small crates | — | Keeps the hotkey, audio, STT, and injection concerns independently testable and swappable |
| Language | Rust | 2021 edition, MSRV 1.77, pinned via `rust-toolchain.toml` | Engineer preference; one language end to end; small, fast binaries fit "local first" |
| App shell | Tauri | `^2.11` from crates.io | Mature, actively maintained, far smaller than Electron, native performance |
| Frontend (scaffold only) | Svelte + TypeScript, built by Vite through Tauri's dev server | Svelte `^5`, Node LTS (20.x), pnpm as package manager | Lightweight, CSS forward, fits the later glassmorphism UI; the Design system spec (4) owns the actual component conventions, this spec only fixes the build tool |
| Global hotkey | `global-hotkey` | `^0.7` from crates.io | Cross platform (macOS/Windows/Linux), actively maintained; no native Wayland support out of the box, requires the libei workaround there |
| Audio capture | `cpal` | latest `0.15.x` from crates.io | The standard cross platform (macOS/Windows/Linux) audio I/O crate in the Rust ecosystem |
| Resampling | `rubato` | latest `0.15.x` from crates.io | Converts `cpal`'s device native rate/format to the 16kHz mono f32 buffer `whisper-rs` requires |
| Local speech to text | `whisper-rs` | git dependency on the Codeberg fork (`https://codeberg.org/tazz4843/whisper-rs`), pinned to a specific commit/tag in `Cargo.toml` | Proven, multi language, GPU backends (Metal/CUDA/Vulkan) with CPU fallback, permissive license; upstream GitHub repo is archived, the actively maintained fork lives on Codeberg |
| STT model | `ggml-base.bin` (multilingual, not the `.en` variant, since language auto detect is planned), bundled inside the app installer, loaded from the app's own resource directory | Whisper.cpp GGML format, MIT/permissive | Bundled, not downloaded, so the scaffold makes zero network calls (AC-4); base size keeps the installer reasonable, model selection (spec 9) lets users swap it later |
| Text injection | `enigo` | `^0.6` from crates.io | Cross platform synthetic keystrokes, MIT licensed; Wayland support is experimental, macOS requires the Accessibility permission |
| Local translation (later slice) | Deferred; constraint fixed here: permissive license only (e.g. `ct2rs` running Argos Translate/OpenNMT CC0/MIT models), no CC-BY-NC models | — | Keeps the project unambiguously redistributable; the specific engine/model is decided in the Translation slice's own `/architect` pass |
| Packaging / build | Cargo workspace, Tauri CLI, GitHub Actions 3 OS matrix (`macos-latest`, `windows-latest`, `ubuntu-latest`) | — | Satisfies AC-2/AC-3 directly |
| Hosting | None; fully local desktop app | — | No server component in this architecture |
| Observability | Local structured logging only (crate choice left to spec 2) | — | No telemetry leaves the machine, matching the local first requirement |

### Repo conventions

- Workspace layout: crates live under `crates/` (`crates/echoflow-app`, `crates/echoflow-hotkey`, etc.); the Tauri frontend lives under `frontend/`.
- Rust edition 2021, MSRV 1.77, pinned via a root `rust-toolchain.toml`.
- Frontend package manager: pnpm; Node LTS (20.x).
- Tauri identity: bundle identifier `dev.echoflow.app`, product name "Echoflow", default window 360x120 (a small floating widget, not a full window).
- macOS: `Info.plist` must declare `NSMicrophoneUsageDescription`, and the app requests the Accessibility permission on first hotkey registration (required by both `global-hotkey` and `enigo`).
- Linux CI (`ubuntu-latest`): install `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, and `libasound2-dev` (or the current Tauri 2 prerequisite list) before `cargo build`/`tauri build`.
- Default hotkey: push to talk on `Cmd+Shift+Space` (macOS) / `Ctrl+Shift+Space` (Windows/Linux), remappable later per spec 6.

### Module boundaries (Cargo workspace)

- `echoflow-app`: the Tauri shell, window/tray management, orchestration
- `echoflow-hotkey`: wraps `global-hotkey`, exposes hotkey down/up events
- `echoflow-audio`: wraps `cpal` + `rubato`, captures microphone buffers and resamples to 16kHz mono f32
- `echoflow-stt`: wraps `whisper-rs`, exposes transcribe(audio) -> text, GPU backends behind Cargo feature flags (`metal`, `cuda`, `vulkan`; default: none, CPU only)
- `echoflow-inject`: wraps `enigo`, exposes insert_text_at_cursor(text)
- `echoflow-translate`: stub crate in this spec, an empty `Translate` trait (`fn translate(text: &str, target_lang: &str) -> String`) with no implementation; the pluggable seam for the later local translation engine

## Consequences

**Positive**:
- One language across the whole app, one toolchain to teach and maintain
- Small, fast binaries; no bundled Chromium or Node runtime
- Every hard requirement (shell, hotkey, injection, local STT) already has a mature, permissively licensed Rust crate
- GPU acceleration available via feature flags without complicating the CPU only path
- Strong license posture end to end (MIT/Unlicense/CC0), matching the open source goal

**Negative / tradeoffs**:
- Rust's learning curve and compile times slow initial iteration compared to a scripting stack
- `global-hotkey` has no native Wayland support; Linux Wayland users need the libei workaround or are limited to X11 at first
- `enigo`'s Wayland text injection is experimental; macOS and Windows paths are solid
- `whisper-rs`'s original GitHub repo is archived; the project now depends on a community maintained fork (Codeberg), which needs periodic health checks as a dependency risk

**Neutral**:
- The frontend webview framework (Svelte + TS) is a separate, adjustable choice; the Design system spec (4) owns the real UI conventions
- The specific local translation engine and model are deferred to the Translation slice's own spec; this spec only fixes the permissive license constraint and the module seam

## Follow-up

- Decide the specific local translation engine/model in the Translation slice's own `/architect` pass, honoring the permissive license constraint fixed here (e.g. `ct2rs` + Argos Translate/OpenNMT CC0 models)
- Design the local data model and app data directory conventions (settings, model registry) in spec 3, Local data model
- Own the frontend framework's component conventions and the glass UI look in spec 4, Design system & glass UI foundation; this spec only fixes Tauri + Svelte/TS for the scaffold
- Verify Wayland behavior for `global-hotkey` and `enigo` early, during the Core dictation loop slice, since both crates have Linux/Wayland caveats; may need a libei based fallback or a documented X11 only v1
- Periodically health check the `whisper-rs` Codeberg fork's maintenance status since the original GitHub repo is archived

## Build plan

1. Scaffold a Cargo workspace (crates under `crates/`, frontend under `frontend/`) with a Tauri 2 app shell (`echoflow-app`, bundle id `dev.echoflow.app`) that boots to a minimal window on macOS, Windows, and Linux dev machines.
2. Add `echoflow-hotkey`, wrapping `global-hotkey`; register the default push to talk hotkey (`Cmd+Shift+Space` macOS / `Ctrl+Shift+Space` Windows/Linux) and log key down/key up events.
3. Add `echoflow-audio`, wrapping `cpal` + `rubato`; capture a short buffer from the default input device while the hotkey is held and resample it to 16kHz mono f32.
4. Add `echoflow-stt`, wrapping `whisper-rs`, loading the bundled `ggml-base.bin` model from the app's resource directory (no download); transcribe the captured buffer to text on the CPU path first.
5. Add `echoflow-inject`, wrapping `enigo`; insert the transcribed text at the OS cursor in whatever app has focus.
6. Add `echoflow-translate` as an empty stub crate (the `Translate` trait, no implementation) so the module seam exists without deciding the engine yet.
7. Wire the crates together behind the Tauri app so the full hotkey to inserted text pipeline runs end to end on all three OSes. This is the tracer bullet; it proves the plumbing and module boundaries that the Core dictation loop slice (feature 5) will thicken.
8. Add the 3 OS CI build matrix (GitHub Actions: `macos-latest`, `windows-latest`, `ubuntu-latest`, installing `libwebkit2gtk-4.1-dev`/`libgtk-3-dev`/`libasound2-dev` on Ubuntu first) running both `cargo build --workspace` and `tauri build`, satisfying AC-3.
9. Feature flag the GPU backends in `echoflow-stt` behind Cargo features `metal`, `cuda`, `vulkan`, defaulting to none (CPU only), so GPU support can be validated opportunistically without blocking the tracer bullet.

## Rationale

Rust now has mature, actively used crates covering every hard requirement this app has: a small native feeling shell (Tauri), system wide hotkeys (`global-hotkey`), cross platform text injection (`enigo`), and local multi language speech to text with GPU support (`whisper-rs`), all under permissive licenses. That combination matches the engineer's stated Rust preference, produces the smallest and fastest binaries of the options considered, and avoids the tripled maintenance cost of a native per OS build. Electron was rejected mainly on footprint and on weaker native hotkey/injection tooling; native per OS and Flutter were rejected mainly on maintenance cost and on immature desktop hotkey/injection support, respectively. The translation engine is deliberately not locked in here: the engineer confirmed permissive licensing matters more than raw quality (Argos Translate/OpenNMT style CC0/MIT models over NLLB's CC-BY-NC weights), but the specific model choice is left to the Translation slice so it can be evaluated against whatever local translation options exist by the time that slice starts.

## References

**Project sources**:
- [docs/scope/scope.md](../scope/scope.md), feature 1 "Stack & architecture", for the acceptance criteria this spec answers, and the project summary for the local first / no cloud calls constraint
- Root `AGENTS.md`: not yet written; spec 2 (Coding standards & tooling) creates it from this scaffold

**Practices & standards**:
- Tracer Bullet build approach, as recorded in the scope header, applied to this spec's Build plan ordering
- Permissive license only constraint for redistributable open source components, per engineer decision during this spec's design conversation

**Links** (web verified 2026-08-29):
- [Tauri release notes](https://tauri.app/release/core/) — current stable Tauri 2.x, actively maintained
- [`global-hotkey` crate](https://crates.io/crates/global-hotkey) — cross platform global hotkey support, Wayland caveat
- [`enigo` crate](https://crates.io/crates/enigo) — cross platform text injection, MIT licensed
- [`whisper-rs` (Codeberg fork)](https://codeberg.org/tazz4843/whisper-rs) — maintained bindings to whisper.cpp after the original GitHub repo was archived
- [Argos Translate](https://github.com/argosopentech/argos-translate) — MIT/CC0 dual licensed local translation, for the Translation slice
- [`ct2rs` crate](https://crates.io/crates/ct2rs) — Rust bindings to CTranslate2, a Rust friendly path to run OpenNMT/NLLB style models offline, for the Translation slice
