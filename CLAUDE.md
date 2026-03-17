# CLAUDE.md — dino_timer

Tauri 2 + SvelteKit 5 + TypeScript desktop app. Package manager: **bun**.

## Project Vision

A **dinosaur-themed desktop timer app** — dino aesthetic, great UI/UX, cross-platform (macOS + Windows). Target: lightweight, runs comfortably in the background.

## Roadmap

### Phase 1 — Features (current)
Build all functionality with **Tailwind CSS from day one**, but keep styling minimal and clean. No custom theme yet — use Tailwind's defaults to create a simple, readable UI. The goal is a neat, uncluttered layout that works, not a polished product.

Features to build:
- Timer logic (start, pause, reset, lap)
- App-wide state management (`src/lib/state.svelte.ts`)
- Tauri IPC commands in Rust for timer state
- System tray support + background behavior
- Notifications and/or sound via Tauri plugins

**Styling rules during Phase 1:**
- Use Tailwind utility classes — no `<style>` blocks, no custom CSS
- Prefer whitespace and typography over decoration — clean > pretty
- Avoid hardcoded colors; use Tailwind's default palette so swapping to a theme later is easy
- No custom fonts, shadows, animations, or illustrations yet
- Keep layouts simple: flex/grid, consistent spacing, that's it

### Phase 2 — UI/UX (after features are complete)
Replace the default Tailwind look with the full dino theme.

**Planned stack additions:**
- **shadcn-svelte** — accessible base components (dialogs, tooltips, etc.) that get fully skinned, no pre-baked look
- **Custom Tailwind theme** in `tailwind.config.js` — dino color palette, custom fonts, spacing scale

**Dino theme direction:**
- Pixel art / chunky typography
- Earthy/jungle color palette
- Custom dino sprites or illustrations
- All theming goes through Tailwind config — no scattered hardcoded values

**Note on Windows:** Tauri uses WebView2 (Chromium-based) on Windows, so the lightweight advantage is reduced (~80–120MB RAM vs ~20–50MB on macOS). This is acceptable. Do not restructure the stack for this — the UX and feature quality matter more.

---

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

## Git

- Commit messages should be short and precise — one line is ideal.
- Format: `type: short description` (e.g. `feat: add participant list`, `fix: clamp index on remove`, `chore: update deps`)
- No need to list every file changed — the diff speaks for itself.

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
- Use Tailwind utility classes for all styling — no `<style>` blocks.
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
