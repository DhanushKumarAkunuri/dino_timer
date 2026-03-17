# CLAUDE.md — dino_timer

Tauri 2 + SvelteKit 5 + TypeScript desktop app. Package manager: **bun**.

## Project Vision

A **dinosaur-themed desktop timer app** — dino aesthetic, great UI/UX, cross-platform (macOS + Windows). Target: lightweight, runs comfortably in the background.

## Roadmap

### Phase 1 — Features (current)
Build all functionality with **Tailwind CSS from day one**, but keep styling minimal and clean. No custom theme yet — use Tailwind's defaults to create a simple, readable UI. The goal is a neat, uncluttered layout that works, not a polished product.

**What's built:**
- Full mob timer backend in Rust — tick loop, turn rotation, break injection, session end, persist/load via tauri-plugin-store
- Typed IPC layer (`src/lib/ipc.ts`) + reactive state module (`src/lib/state.svelte.ts`)
- WoW-themed UI: lobby screen (participant list + settings), session HUD (driver nameplate, cast bar, party frames, game menu)
- Avatar registry abstraction (`src/lib/avatars.ts`) — IDs stored in Participant.emoji, renderAvatar() maps to display value; swap assets later by editing avatars.ts only
- Mini overlay window: appears on minimize, 160×160 transparent square anchored bottom-right, click to restore, shows driver + countdown

**What's still needed in Phase 1:**

#### 1. Sound & Notifications
- Play a chime when a turn ends (`turn_changed` event is already emitted by the ticker)
- Play an alert sound when a break starts
- Play a fanfare when the session completes (`session_complete` event already emitted)
- Use `tauri-plugin-notification` for OS-level alerts as a fallback
- Keep audio files small — short WAV/OGG clips, bundled in `src/assets/sounds/`

#### 2. System Tray
- Add a tray icon so the app is reachable even when the window is closed (not just minimized)
- Tray menu: Show Window, Next Turn, Pause/Resume, Quit
- Use `tauri-plugin-tray` — register in `lib.rs` setup
- Tray icon should reflect state (running vs paused) — swap icon asset

#### 3. Dino Walking Progress Bar
- A dino sprite that walks along the session progress bar as time advances
- Decided approach: **CSS animation + session progress %** — no canvas needed
- The dino position = `(elapsed_session_secs / session_duration_secs) * 100%`
- Sprite is a pixel-art dino (PNG or SVG); walking frames via CSS `animation: walk steps(N)`
- Lives in `CastBar.svelte` or a new `DinoBar.svelte` component
- Blocked on having the actual sprite asset — placeholder emoji works for now
- When Phase 2 starts, swap the emoji for the real sprite

#### 4. Pre-ship: Tighten CSP
- `csp` is currently `null` in `tauri.conf.json` — must be locked down before any release
- Scope to `default-src 'self'`, allow only what's needed (fonts, no external fetches)

---

### Phase 2 — UI/UX (after features are complete)
Replace the default Tailwind look with the full dino theme.

**Planned stack additions:**
- **shadcn-svelte** — accessible base components (dialogs, tooltips, etc.) that get fully skinned, no pre-baked look
- **Custom Tailwind theme** in `tailwind.config.js` — dino color palette, custom fonts, spacing scale

**Dino theme direction:**
- Pixel art / chunky typography
- Earthy/jungle color palette
- Custom dino sprites or illustrations (the walking dino bar is the first one)
- All theming goes through Tailwind config — no scattered hardcoded values
- Current WoW gold palette (`wow-*` classes in `app.css`) is a placeholder — rip it out and replace with the dino theme in one pass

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
- Transparent windows on macOS require `macOSPrivateApi: true` in `tauri.conf.json` — already set.
- Tauri v2 has no `Minimized` WindowEvent — minimize detection is done by polling `is_minimized()` each second inside the ticker loop (`spawn_ticker` in `commands.rs`).
- The overlay is a second WebviewWindow (`label: "overlay"`). It has its own SvelteKit route at `src/routes/overlay/` with `prerender: true` so the static adapter emits `/overlay/index.html`. The overlay manages its own state listener independently of the main window.
- `turn_changed` event is emitted by the ticker whenever `current_index` changes mid-session — hook into this for sounds.
