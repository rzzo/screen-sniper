# AGENTS.md

## Purpose
Project guidance for agents working in this repository. Keep changes small, typed, and end-to-end verified.

## Stack and Scope
- Frontend: Svelte 5 (runes) + TypeScript + Vite + Tailwind + Bits UI/shadcn-style components.
- Desktop shell: Tauri 2 with Rust backend.
- OS target: macOS (capture flow depends on native macOS APIs and `screencapture` behavior).
- AI integration: OpenAI Responses API from Rust (`src-tauri/src/openai.rs`), API key stored in macOS Keychain.

## Runbook
- Install deps: `npm install`
- Frontend dev server: `npm run dev`
- Typecheck/diagnostics: `npm run check`
- Unit tests (TS): `npm test`
- Frontend build: `npm run build`
- Tauri dev app: `npm run tauri:dev`
- Tauri build: `npm run tauri:build`

If you changed both frontend and backend behavior, run at least:
1. `npm run check`
2. `npm test`
3. `npm run tauri:dev` (smoke test the changed flow)

## Architecture Map
- App shell/orchestration: `src/App.svelte`
- Feature components: `src/lib/components/features/*`
- UI primitives: `src/lib/components/ui/*`
- Frontend Tauri wrappers: `src/lib/services/desktop-api.ts`
- Shared frontend types: `src/lib/types/domain.ts`
- Rust command handlers: `src-tauri/src/commands.rs`
- Rust app bootstrap + command registration: `src-tauri/src/lib.rs`
- Capture implementation: `src-tauri/src/native_capture.rs`
- OpenAI + keychain integration: `src-tauri/src/openai.rs`
- Persistence/state: `src-tauri/src/storage.rs`
- Tauri config/capabilities: `src-tauri/tauri.conf.json`, `src-tauri/capabilities/default.json`

## Change Rules
- Prefer minimal, local edits; do not refactor unrelated files.
- Preserve Svelte 5 runes style (`<svelte:options runes={true} />`, `$state`, `$derived`).
- Keep TypeScript strict-safe; do not bypass typing with `any` unless unavoidable.
- Maintain command/type parity across layers:
  - Rust command in `commands.rs`
  - registration in `src-tauri/src/lib.rs` (`generate_handler!`)
  - wrapper in `src/lib/services/desktop-api.ts`
  - payload/result types in `src/lib/types/domain.ts` (and Rust models if needed)
- Do not store secrets in code, logs, or config files.
- Keep OpenAI key handling in keychain-only pathways.

## Tauri/Capture Specific Notes
- Interactive area/window capture uses session commands (`capture_session_start`, commit/cancel), not `capture_start`.
- Fullscreen capture can use direct command path.
- Overlay windows and main window positioning are tightly coupled; avoid changing window labels/URL query params without updating both sides.
- Capability permissions live in `src-tauri/capabilities/default.json`; update capabilities if new window/global APIs are used.

## Files to Avoid Editing Manually
- Build output: `dist/*`
- Rust build artifacts: `src-tauri/target/*`
- Generated schemas in `src-tauri/gen/schemas/*` unless the task is specifically schema/config generation.

## Definition of Done
- Behavior works in the relevant UI flow.
- `npm run check` passes.
- `npm test` passes (or note why not run/failing).
- If Tauri/Rust behavior changed, smoke test in `npm run tauri:dev`.
- Summarize what changed and any follow-up risk.
