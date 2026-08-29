# Echoflow

A free, open source, local first voice dictation widget (macOS, Windows, Linux). No cloud calls, no account.

## Stack

- **Language / Runtime**: Rust (2021 edition), pinned via `rust-toolchain.toml` (1.98.0)
- **Framework**: Tauri 2 (app shell) + Svelte 5 / TypeScript frontend (SvelteKit, Vite)
- **Key dependencies**: `global-hotkey` (system hotkeys), `cpal`+`rubato` (audio capture/resample), `whisper-rs` (local speech to text), `enigo` (text injection)
- **Package manager**: Cargo (Rust workspace, `crates/`), pnpm (`frontend/`)

## Build approach

**Tracer Bullet**: prove the whole hotkey to inserted text pipeline works end to end before thickening any one part of it.

## Commands

```bash
# Install (git config is local, not versioned; run it once per clone)
cargo build --workspace && pnpm --dir frontend install && git config core.hooksPath .githooks

# Dev server
cd crates/echoflow-app && ../../frontend/node_modules/.bin/tauri dev

# Build (the real bundle, all 3 OSes; Linux CI scopes to --bundles deb,rpm, AppImage unresolved)
cd crates/echoflow-app && ../../frontend/node_modules/.bin/tauri build

# Test
cargo test --workspace

# Lint + format (also run by the pre-commit hook)
cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings
pnpm --dir frontend run lint && pnpm --dir frontend run format:check && pnpm --dir frontend run check
```

## Specs

Stored in `docs/specs/`. Format: `docs/specs/NNNN-title.md`.

## Rules

- SOLID OOP: one crate per concern (`echoflow-hotkey`, `echoflow-audio`, `echoflow-stt`, `echoflow-inject`), each wrapping one dependency behind a narrow interface. Dependency Inversion: wire dependencies explicitly, no service locator/global registry.
- Favor composition; keep structs/impls small and single purpose.
- Every `pub` item carries a doc comment on the non-obvious why, not the what. A comment explains a hidden constraint or gotcha (e.g. why `Pipeline` stays pinned to one thread); it never restates what the signature already says. No mandated comment block on every function.
- Error handling: a `thiserror` enum per crate (see `echoflow-audio::AudioError`), never bare `String` or unwrapped panics outside tests.
- TypeScript strict mode (already set in `frontend/tsconfig.json`), no `any`.
- Accessibility baseline (WCAG AA) once the real UI lands (spec 4 owns the design system).
- Conventional commit messages (`feat:`, `fix:`, `chore:`, …).

## Tooling

- Rust: `rustfmt` (`rustfmt.toml`) + `clippy`, both clean (`cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings`).
- Frontend: ESLint (`eslint.config.js`) + Prettier (`.prettierrc.json`), via `pnpm --dir frontend run lint` / `format:check`; `svelte-check` for typecheck (`pnpm --dir frontend run check`).
- Pre-commit: `.githooks/pre-commit` (fmt+clippy always; frontend lint/format/typecheck when `frontend/` is staged). Wired via `git config core.hooksPath .githooks`, run once per clone (see Commands above).
- Testing gate: `cargo test` (13 tests so far); a JS framework (Vitest) once the frontend has real logic.
- CI (`.github/workflows/build.yml`): a `lint` job (fmt, clippy, frontend lint/format/typecheck) plus the existing 3-OS `build` job, which now also runs `cargo test --workspace` (Linux under `xvfb-run`, since `echoflow-hotkey`'s tests register a real OS hotkey and Linux needs a display server for that).

## Git

- integration: on
- branch prefix: feat/
- commit: per-milestone

## Agent skills

- [tauri-app-global-shortcut](.agents/skills/tauri-app-global-shortcut/): `full-stack-skills/tauri-skills`, Tauri v2 global shortcut handling, matches `echoflow-hotkey`'s use of `global-hotkey`
- [tauri-setup](.agents/skills/tauri-setup/): `full-stack-skills/tauri-skills`, Tauri v2 prerequisites across macOS/Windows/Linux
- [tauri-security](.agents/skills/tauri-security/): `full-stack-skills/tauri-skills`, Tauri v2 capabilities/ACL permission model (microphone, Accessibility)
- [svelte-core-bestpractices](.agents/skills/svelte-core-bestpractices/): `sveltejs/ai-tools`, writing modern, correct Svelte 5

Declined: none. No MCP servers found relevant to this stack (native Rust crates and desktop APIs, not client/service protocols).

## Mandatory execution loop

Every agent (this one, `/develop`, or otherwise) working in this repo follows this loop per task. Adapted from a generic Next.js/tRPC "guardrails" template to what this project actually is (a Cargo workspace, no backend, no tenants) rather than its literal file names.

**1. Before implementing — reuse check:**
- `grep -r <the concept> crates/*/src` before writing new logic. This repo already wraps every hard dependency once (`echoflow-hotkey` = `global-hotkey`, `echoflow-audio` = `cpal`+`rubato`, `echoflow-stt` = `whisper-rs`, `echoflow-inject` = `enigo`); a second wrapper for the same concern is a bug, not a feature.
- New behavior belongs in the crate that already owns that concern, not bolted onto `echoflow-app` (which is wiring only, see `crates/echoflow-app/src/lib.rs`'s `Pipeline`).
- Single source of truth for shared constants (the default hotkey, the target sample rate, the bundle identifier): the crate that owns them (`echoflow_audio::TARGET_SAMPLE_RATE`, `echoflow_hotkey::default_push_to_talk()`), never a second hardcoded copy.

**2. While implementing:**
- Keep the crate boundary: `echoflow-audio` never imports `tauri`; `echoflow-hotkey`/`echoflow-stt`/`echoflow-inject` never import each other. Only `echoflow-app` is allowed to depend on all of them.
- Error handling, doc comments, and the rest of `## Rules` above still apply.

**3. Before declaring a task done — verify gate:**
- `cargo fmt --check && cargo clippy --workspace && cargo test --workspace` (frontend: `pnpm --dir frontend check` once it has real logic). Do not mark a task finished until this passes cleanly.
- For anything touching the real hotkey/audio/STT/injection pipeline, prefer `/check verify` (drives the actual app) over trusting a green build.

## Context files

<!-- Nested AGENTS.md files are listed here as they are created -->

_Drafted by /audit from the repo, worth a quick human pass. Edit freely: once a line stops matching this draft, later runs treat it as curated and will flag rather than overwrite it._
