# CLAUDE.md — dino_timer

Tauri 2 + SvelteKit 5 + TypeScript desktop app. Package manager: **bun**.

## Commands

```bash
bun run tauri dev       # start full app (Rust + frontend)
bun run dev             # frontend only
bun run check           # svelte-check + tsc
bun run tauri build     # production bundle
```

## Stack

- **Frontend:** Svelte 5 (runes API), SvelteKit 2, TypeScript, Vite
- **Backend:** Rust, Tauri 2
- **IPC:** `invoke()` from `@tauri-apps/api/core`

---

## Code Quality

- Run `bun run check` (svelte-check + tsc) before considering any feature done — fix all errors and warnings.
- Run `cargo clippy` in `src-tauri/` before committing Rust code. No warnings allowed.
- `strict: true` in TypeScript is non-negotiable. No `any`.

## Testing

- Write tests before or alongside new features, not after.
- Rust: use `#[cfg(test)]` modules with `#[test]` for unit tests. Run with `cargo test` inside `src-tauri/`.
- Frontend: add component/logic tests for non-trivial behavior.
- Test the happy path and at least one failure/edge case per feature.

## Frontend (Svelte 5)

**Always use runes — never legacy Svelte 4 syntax.**

```svelte
<!-- Good -->
let count = $state(0);
let doubled = $derived(count * 2);
$effect(() => { console.log(count); });

<!-- Bad — legacy, don't use -->
$: doubled = count * 2;
```

- Keep components under ~150 lines; split when they grow.
- Co-locate styles in `<style>` blocks — no global stylesheet sprawl.
- Shared state goes in `src/lib/state.svelte.ts`, types in `src/lib/types.ts`.
- All `invoke<T>()` calls must be explicitly typed and wrapped in `try/catch`.

## Rust (src-tauri)

- Run logic in `lib.rs`; keep `main.rs` as the entry point only.
- Never `unwrap()` or `expect()` in command handlers — return `Result<T, String>` at minimum.
- One command = one clear responsibility. Keep IPC surface small.

## Security

- CSP is currently `null` — tighten it before shipping.
- Never pass unsanitized user input into Rust fs/shell operations.
- Scope Tauri capabilities to the minimum needed (`src-tauri/capabilities/`).

## Gotchas

- SPA mode is intentional (`ssr: false` in `+layout.ts`). Do not add server routes.
- `bun run tauri dev` handles starting the Vite dev server automatically — don't run them separately.
- Rust changes require a full recompile (10–30s). Svelte changes hot-reload instantly.
- Window is fixed at 800×600 — design for this, not a browser tab.
