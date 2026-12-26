# Implementation Plan: poe2-overlay (v0.1)

Task list target: [`tasks/todo.md`](./todo.md)
Spec source of truth: [`SPEC.md`](./SPEC.md)
Capability index: [`CAPABILITY-MAP.md`](./CAPABILITY-MAP.md)

## Overview

Build **v0.1 (Core Loop MVP)** of `poe2-overlay` — a ToS-safe, open-source, local-first Tauri v2 overlay for Path of Exile 2 (Windowed Fullscreen & Windowed). Delivery is organized into 7 sequential phases (Phases 0–6) using thin vertical slices, starting with a working **Demo/Sandbox Mode** early so every subsequent feature is immediately inspectable and testable even without PoE 2 running.

## Architecture Decisions

| Decision | Choice | Rationale |
|---|---|---|
| Desktop Framework | **Tauri v2** (Rust + React/TS/Tailwind v4) | Balances ~60–100 MB lightweight footprint with CSS-variable theming and the largest open-source contributor pool. |
| Overlay Input Model | Dynamic `WS_EX_TRANSPARENT` hit-testing against frontend `HitRect[]` | Keeps gameplay 100% click-through while letting hovered pinned HUD widgets, popups, and Edit Layout mode accept clicks naturally; `Esc` restores focus to PoE 2. |
| Platform Abstraction | `WindowTracker` and `HotkeySender` Rust traits | Delivers rock-solid Win32 integration for v0.1 while keeping core logic OS-agnostic for future Linux AppImage support. |
| Hybrid Market Data | Local SQLite TTL cache (aggregator feeds) + on-demand official `/api/trade2` with dynamic `X-Rate-Limit-*` parser | Instant (< 100 ms) currency/unique checks with zero rate-limit pressure, plus accurate rare item searches without risking GGG rate bans. |
| Gear Comparison | Zero-setup clipboard slot snapshots + JSON stat-weight profiles | Works immediately for new players without requiring PoB2 setup or GGG OAuth login; extensible via shareable JSON profiles. |
| Demo / Sandbox Mode | Built in Phase 0 alongside theme tokens | Unblocks rapid UI/UX iteration, automated screenshots, and open-source contributors who don't have PoE 2 installed. |
| Windows Code Signing (v0.1) | Unsigned v0.1 builds + SHA-256 checksums + SmartScreen note | Zero-friction initial open-source release; evaluate free OSS signing (e.g., SignPath) prior to v1.0. |

## Dependency Graph

```text
Phase 0: Scaffold + Themes + Demo Mode (Tasks 1-2)
   │
   ├──► Phase 1: Overlay Shell (Tasks 3-5)
   │       Win32 Window Tracker ─► Click-Through & Hotkeys ─► Draggable Widget Layout
   │
   └──► Phase 2: Item Parser (Tasks 6-8)
           Clipboard Capture ─► Header/Stats Parser ─► Mods/Tiers/Affix Parser
                                     │
         ┌───────────────────────────┴───────────────────────────┐
         ▼                                                       ▼
Phase 3: Market Client & Currency (Tasks 9-12)      Phase 5: Gear Compare (Tasks 16-17)
   SQLite Cache + Aggregator                           Slot Snapshots + Diff/Craftability
   ─► First-Launch League Prompt                       ─► Stat-Weight Profiles + Compare UI
   ─► Converter Popup + Tooltips
   ─► Pinned Rate Ticker Widget
         │
         ▼
Phase 4: Price Check (Tasks 13-15)
   Trade2 Client + Rate Limiter
   ─► Instant Currency/Unique Popup
   ─► Interactive Rare Item Popup + Histogram
         │
         └───────────────────────────┬───────────────────────────┘
                                     ▼
Phase 6: Settings Drawer & v0.1 Release Pipeline (Tasks 18-19)
```

## Phased Roadmap

### Phase 0: Foundation & Demo Mode
- **Task 1:** Toolchain verification, Tauri v2 + React/TS/Tailwind v4 scaffold, base IPC wiring, and GitHub Actions CI (`ci.yml`).
- **Task 2:** CSS-variable theme presets (**PoE 2 Native Dark**, **Clean Minimal Dark**), shared typography/tokens, and Demo/Sandbox Mode harness.
- **Checkpoint 1:** App boots cleanly in Demo Mode with theme toggle; CI checks pass.

### Phase 1: Overlay Shell (`overlay-shell`)
- **Task 3:** `WindowTracker` trait + Win32 PoE 2 window detection, DPI-aware client bounds sync, and Alt-Tab auto-hide.
- **Task 4:** Dynamic `WS_EX_TRANSPARENT` click-through hit-testing (`HitRect[]`), `Esc` focus return, and global hotkey registration.
- **Task 5:** Draggable/pinnable HUD widget layout engine, Edit Layout mode overlay, and `settings.json` / `layout.json` persistence.
- **Checkpoint 2:** Click-through verified over desktop/PoE 2, Alt-Tab hides overlay, Edit Layout persists across restart.

### Phase 2: Item Parser (`item-parser`)
- **Task 6:** ToS-safe `Ctrl+Alt+C` / `Ctrl+C` clipboard capture with save/restore guard + Demo Mode fixture injector.
- **Task 7:** PoE 2 item header, rarity, item class, stack, sockets, weapon DPS & defense parser + checked-in real item fixtures.
- **Task 8:** Mod line parser (implicit/explicit/rune/enchant/corrupted), `Ctrl+Alt+C` tier/prefix/suffix metadata, and open affix slot summary.
- **Checkpoint 3:** 100% pass rate on `fixtures/items/*.txt` and verified clipboard preservation.

### Phase 3: Market Client & Currency Exchange (`market-client`, `currency-exchange`)
- **Task 9:** Local SQLite TTL cache + active league discovery + community aggregator adapter (currencies, uniques, 7d sparklines).
- **Task 10:** First-launch challenge league selector prompt (`LeaguePromptModal`) persisted in `settings.json`.
- **Task 11:** Currency Exchange converter popup with 7-day SVG sparklines and new-player "What does this currency do?" tooltips.
- **Task 12:** Optional pinned Currency Rate Ticker HUD widget with clickable pair swapping.
- **Checkpoint 4:** Cached lookup < 100 ms, first-launch league selection works, offline stale-cache fallback works cleanly, pinned ticker stays clickable while rest of overlay passes clicks through.

### Phase 4: Price Check (`price-check`)
- **Task 13:** Official PoE 2 Trade API (`/api/trade2`) client with dynamic `X-Rate-Limit-*` / `Retry-After` limiter and mocked HTTP tests.
- **Task 14:** Instant Price Check popup for currencies & uniques backed by local aggregator cache + PoE 2 Trade URL link.
- **Task 15:** Interactive Rare Item Price Check popup with toggleable mod filters, price distribution histogram, outlier trimming, and rate-limit countdown UX.
- **Checkpoint 5:** Full end-to-end Price Check flow works in both Demo Mode and live PoE 2 Windowed Fullscreen.

### Phase 5: Gear Compare (`gear-compare`)
- **Task 16:** Zero-setup clipboard equipped-slot snapshots (`pin`/`clear` per slot) + side-by-side stat diff & craftability breakdown engine.
- **Task 17:** Editable/importable JSON stat-weight profiles + Gear Compare popup UI (`VerdictBadge`, affix bar, delta table).
- **Checkpoint 6:** Comparing fixture/live items against pinned slots produces accurate verdicts and custom weights update scores live.

### Phase 6: Customization & v0.1 Release
- **Task 18:** Settings drawer (keybind editor, league selector, theme switcher + custom CSS editor, full JSON config/profile bundle import & export).
- **Task 19:** GitHub Actions release workflow (`release.yml`) for unsigned Windows NSIS installer + portable `.zip` + SHA-256 checksums, Tauri auto-updater config, and v0.1 verification pass.
- **Checkpoint 7 (v0.1 Complete):** All `SPEC.md` Section 10 success criteria verified.

### Phase 7 (Post-v0.1 Preview — Out of Scope for `todo.md` Checklist)
- `mod-explainer`: Plain-English mod/orb explainer packs (community JSON).
- `plugin-runtime`: Sandboxed JS/CSS widget plugin API with permission manifest.
- Optional PoB2 build import, optional GGG login/session, optional `Client.txt` helpers, Linux AppImage release.

## Parallelization Opportunities

- **After Phase 0:** `overlay-shell` (Tasks 3–5) and `item-parser` (Tasks 6–8) have zero mutual dependencies and can be developed in parallel.
- **After Phase 2:** `gear-compare` (Tasks 16–17) depends only on `overlay-shell` + `item-parser` and can proceed in parallel with `market-client` / `currency-exchange` / `price-check`.
- **Fixtures & Copy:** Collecting anonymized `fixtures/items/*.txt` and authoring `data/currency-tooltips.json` can happen in parallel with backend tasks.

## Risks and Mitigations

| Risk | Impact | Mitigation |
|---|---|---|
| PoE 2 patches alter clipboard text formatting | High | Keep parser regexes centralized in `item_parser`, maintain real regression fixtures in `fixtures/items/`, and gracefully fall back when optional sections change. |
| Aggregator API schema changes or downtime (`poe2scout` / `poe.ninja`) | Med | Isolate endpoints behind a `MarketDataProvider` trait; serve last-good SQLite cache marked `isStale: true` on failure. |
| Official `/api/trade2` rate limits or Cloudflare challenges | High | Parse `X-Rate-Limit-*` dynamically on every response, never auto-poll trade searches, cap fetch count, and always offer an "Open on Trade Site" fallback link. |
| Win32 click-through edge cases (focus stealing, stuck `WS_EX_TRANSPARENT`) | High | Use `WS_EX_NOACTIVATE` for passive HUD hover, debounce cursor hit-testing cleanly, and provide a hard `Esc` + tray reset command to recover focus/click-through instantly. |
| Per-monitor DPI scaling / multi-monitor window offset mismatch | Med | Track physical client rect via Win32 `ClientToScreen` + monitor DPI factor; test with 100% / 125% / 150% scaling in Checkpoint 2. |
| Missing Rust MSVC toolchain on contributor machines | Low | Document exact `rustup`, MSVC Build Tools, and WebView2 steps in `README.md`; provide Demo Mode so frontend contributors can work with Node alone once mocks are in place. |

## Resolved Decisions

Tracked canonically in [`SPEC.md` Section 11](../SPEC.md#11-resolved-decisions):
1. App display name & GitHub repo slug: **`poe2-overlay`** (for now).
2. Default global hotkeys: **`Ctrl+D`** (Price Check), **`Ctrl+E`** (Currency Exchange), **`Ctrl+Shift+D`** (Gear Compare), **`Ctrl+Shift+L`** (Edit Layout).
3. First-launch league selection: **Prompt the user once** via `LeaguePromptModal` to select their challenge league (`AppSettings.league` starts `null`), changeable anytime in Settings.
4. Windows code signing: **Unsigned v0.1 builds** with SHA-256 checksums and a Windows SmartScreen note in `README.md`; evaluate free OSS signing (e.g., SignPath) before v1.0.
