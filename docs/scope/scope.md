# Scope: Echoflow (open source, local, cross platform)

A free, open source, local first voice dictation widget: press a hotkey anywhere, speak, and get fast, private, on device transcription (auto detected language) with optional translation, inserted straight into whatever app has focus. No cloud calls, no account, nothing leaves the machine.

**Build approach:** Tracer Bullet (prove the whole hotkey to inserted text pipeline works end to end before thickening any one part of it).
**Workflow:** Beta (after `/develop`: `/check verify` on the real app, then `/test`). A feature's own tier tag overrides this default.

_You are in charge. Every box below is a **suggestion**, not a gate: run any, skip any, and mark a feature `done` when you decide it is. The one thing the workflow asks is that a load bearing decision gets written down as a spec, not that any particular check runs._

## At a glance

| # | Feature | Phase | Status |
|---|---------|-------|--------|
| 1 | Stack & architecture | Foundation | done |
| 2 | Coding standards & tooling | Foundation | done |
| 3 | Local data model | Foundation | planned |
| 4 | Design system & glass UI foundation | Foundation | planned |
| 5 | Core dictation loop | Slice 1 | planned |
| 6 | Toggle mode & hotkey customization | Slice 2 | planned |
| 7 | Language auto detect | Slice 3 | planned |
| 8 | Translation to a target language | Slice 4 | planned |
| 9 | Model selection & download management | Slice 5 | planned |
| 10 | Glassy floating widget & tray polish | Slice 6 | planned |
| 11 | Settings & preferences panel | Slice 7 | planned |

## Foundations

### 1. Stack & architecture
Pick the cross platform desktop stack (app shell/runtime, local speech to text engine, hotkey/text injection approach per OS) and scaffold a runnable project.
**Done when:** the stack is recorded in a spec and an empty scaffold boots on macOS, Windows, and Linux dev machines and passes build.
- [x] Decide the stack (spec): `/architect stack & architecture` — spec [0001](../specs/0001-stack-and-architecture.md)
- [x] Build it: `/develop stack & architecture` · code in [crates/](../../crates/), [frontend/](../../frontend/)
  - [x] Tauri 2 scaffold boots on macOS, Windows, and Linux dev machines — CI-verified on all three: [run 33247499100](https://github.com/NabilJint/echoflow/actions/runs/33247499100)
  - [x] Hotkey capture + audio capture wired (push to talk, resampled to 16kHz mono f32) — smoke tested at runtime on macOS (hotkey registers and its event loop runs; `cpal`+`rubato` capture and resample real audio); compiles clean on Windows/Linux per CI
  - [x] Local STT wired end to end on the CPU path (bundled `ggml-base.bin`) — smoke tested at runtime on macOS: model loads, `whisper-rs` transcribes a real buffer; compiles clean on Windows/Linux per CI
  - [x] Text injection wired; full hotkey to inserted text pipeline runs end to end — verified live on macOS during `/check verify`: pressed and held the real Cmd+Shift+Space hotkey via synthetic OS key events, the app captured audio, transcribed it, and injected the result into a scratch TextEdit document (`[MUSIC]`, a plausible read of ambient room sound). Compiles clean on Windows/Linux per CI, but the live interactive pipeline has only been exercised on macOS
  - [x] 3 OS CI build matrix green (`cargo build --workspace` + `tauri build`) — all three green: [run 33247499100](https://github.com/NabilJint/echoflow/actions/runs/33247499100) (Linux scoped to `--bundles deb,rpm`; AppImage bundling is a known follow-up, see spec 1's Follow-up)
- [x] Verify it: `/check verify` — PASS, all 5 acceptance criteria met (2026-08-29)
- [x] Test it: `/test` — 13 tests passing across `echoflow-audio` (push_mono/resample logic), `echoflow-hotkey` (default combo + live translate), `echoflow-stt` (model load error path; 2 more `#[ignore]`d, need the bundled model, both pass locally)

### 2. Coding standards & tooling
Capture conventions, then install lint, format, and pre-commit enforcement from the real scaffolded project.
**Done when:** root `AGENTS.md` reflects the real stack, and lint/format/pre-commit run clean.
- [x] Capture conventions + tooling choices: `/audit` — root [AGENTS.md](../../AGENTS.md) written, tooling choices recorded (rustfmt+clippy, ESLint+Prettier, pre-commit gate, extend CI)
- [x] Install it: `/develop coding standards & tooling` · code in [rustfmt.toml](../../rustfmt.toml), [.githooks/](../../.githooks/), [frontend/eslint.config.js](../../frontend/eslint.config.js) — rustfmt+clippy, ESLint+Prettier+svelte-check, a pre-commit hook, and a `lint` CI job all wired in and verified clean

**Done.** Both halves of Done when verified live via `/verify` (PR [#1](https://github.com/NabilJint/echoflow/pull/1), run [33253968928](https://github.com/NabilJint/echoflow/actions/runs/33253968928), all green): `AGENTS.md` reflects the real stack, lint/format/pre-commit run clean, and the pre-commit hook + CI lint job were both proven to actually block bad commits/PRs, not just pass when everything's already fine. PR not yet merged to `main`.

### 3. Local data model · needs a decision
Everything the app remembers on disk: user settings (hotkeys, languages, model choice), downloaded model registry, no transcript history by default (privacy first). Fully local, no server, no account.
**Done when:** entities and storage location(s) support later slices (auto detect, translation, model switching) without a breaking migration, and nothing is written off device.
- [ ] Design it (spec): `/architect local data model`

### 4. Design system & glass UI foundation · needs a decision
The Apple style glassmorphism visual language (blur, translucency, motion) and base components, built to degrade gracefully where native OS blur isn't available (Windows/Linux).
**Done when:** `design.md` covers the glass look, type/color/spacing/components, and base components handle focus and keyboard; a documented fallback exists for platforms without native blur.
- [ ] Design it (spec): `/architect design system & glass UI foundation`

## Slice 1: Core dictation loop

### 5. Core dictation loop · needs a decision
The walking skeleton: hold the push to talk hotkey anywhere, speak, release, and the locally transcribed text (single default language, no translation yet) is inserted at the cursor in whatever app has focus. Minimal but real UI feedback while listening/transcribing.
**Done when:** a user can hold the hotkey in any focused app, speak, release, and see the transcribed text inserted at the cursor, on all three target platforms, with no network calls made.
- [ ] Design it (spec): `/architect core dictation loop`

## Slice 2: Toggle mode & hotkey customization

### 6. Toggle mode & hotkey customization
Add a press to start / press to stop toggle mode alongside push to talk, and let the user remap both hotkeys.
**Done when:** the user can dictate via either push to talk or toggle, choose which is active, and rebind both hotkeys from settings; changes persist locally.
- [ ] Build it: `/develop toggle mode & hotkey customization`

## Slice 3: Language auto detect

### 7. Language auto detect · needs a decision
Detect the spoken language automatically instead of assuming a fixed default, across all languages the local model supports.
**Done when:** dictating in any supported language transcribes correctly without the user selecting it, and detection latency doesn't visibly slow the core loop.
- [ ] Design it (spec): `/architect language auto detect`

## Slice 4: Translation to a target language

### 8. Translation to a target language · needs a decision
Optionally translate the detected/transcribed text into one configured target language before inserting it, per the user's settings.
**Done when:** with translation enabled and a target language set, inserted text is translated; with it disabled, the original transcription is inserted unchanged.
- [ ] Design it (spec): `/architect translation to a target language`

## Slice 5: Model selection & download management

### 9. Model selection & download management · needs a decision
First run model picker (speed/accuracy tradeoff) and a settings screen to download, switch, or remove local speech models.
**Done when:** on first run the user picks and downloads a model before dictating, and can later switch or remove models from settings without reinstalling the app.
- [ ] Design it (spec): `/architect model selection & download management`

## Slice 6: Glassy floating widget & tray polish

### 10. Glassy floating widget & tray polish
Thicken the UI segment of the working thread: replace the minimal listening indicator from Slice 1 with the full glass floating overlay (appears near cursor while dictating) plus a persistent tray/menu bar icon showing app state.
**Done when:** the floating overlay matches the glass design system while dictating and disappears after, and the tray icon reflects idle/listening/transcribing/error states on all three platforms.
- [ ] Build it: `/develop glassy floating widget & tray polish`

## Slice 7: Settings & preferences panel

### 11. Settings & preferences panel
One place to manage everything: hotkeys, auto detect on/off, translation on/off and target language, active model, launch at login.
**Done when:** every preference from earlier slices is editable in one settings window, changes take effect without restarting the app, and all values persist locally.
- [ ] Build it: `/develop settings & preferences panel`

## Deferred
Out of scope for the current build pass, kept so the plan stays honest.
- **Transcript history/log**: local searchable history of past dictations · needs a decision
- **Custom vocabulary & corrections**: user defined words/phrases the model should prefer · needs a decision
- **Voice commands & formatting**: spoken punctuation/formatting control · needs a decision
- **Auto update & packaging**: signed installers, in app updates · needs a decision
- **App UI localization**: translating the app's own interface (distinct from dictation language support) · needs a decision

## Legend

**The decision box.** Every feature carries exactly one, the sub task whose label ends with `(spec)`. Its wording varies (`Design it (spec)` normally, `Decide the stack (spec)` on Stack & architecture), so skills locate it by that `(spec)` suffix, never by an exact label. Every other box is an execution box and `/architect` never ticks one.

**Feature lifecycle**: the scope updates as a feature moves; each row is what it shows and who sets it:

| State | Set by | The feature shows |
|---|---|---|
| `planned` · needs a decision | `/scope` | one box: `Design it (spec): /architect <feature>` |
| `in-progress` (designed) | **`/architect` at spec capture** | `Design it` ticked; spec linked; `Build it: /develop <feature>` + **2 to 5 milestones**; the tier's closing boxes (`Verify it` Alpha+, `Test it` Beta+, `Review it` + `Document it` GA); any surfaced follow-up enrolled |
| `in-progress` (building) | `/develop` | milestone sub-boxes tick one by one; code pointer filled |
| `in-progress` (verified) | `/check verify` | `Build it` + milestones ticked; `Verify it` ticked |
| `done` | **you, when you decide it is** (any skill sets it when you say so); `/sync` reconciles | the boxes you ran are ticked, ones you skipped are recorded as skipped; the tier's last stage (`Beta` → after `/test`) is the *suggested* point to call it done, never a gate; `/sync` captures conventions |

- **Next step** = the first unticked box (always a command or a tracked milestone).
- **needs a decision** = run `/architect` first; otherwise straight to `/develop` (or `/audit` for standards & tooling). The tag drops once the spec is captured.
- **Atomic build tasks live in the spec's `## Build plan`, not here**: the scope carries only the milestone rollup.
- **Status** `planned` → `in-progress` → `done`, plus `existing` (pre-workflow) and `dropped` (de-scoped, kept for history).
- **Workflow tier tag** beside a heading (e.g. `· GA`, `· Prototype`) overrides the project default `**Workflow:**` tier for that one feature; no tag = inherit.
- **Workflow** (header line) is the project default tier: **Beta** = `/check verify` then `/test` after `/develop`. `done` is your call, not gated on these; a skipped stage is recorded as skipped.
- **Pointer line** (`spec <n> · code in <path>`): the spec link added by `/architect`, the code path by `/develop`.
