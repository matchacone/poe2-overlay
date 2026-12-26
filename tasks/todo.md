# Task Breakdown: poe2-overlay (v0.1)

Implementation plan: [`tasks/plan.md`](./plan.md)
Technical spec: [`SPEC.md`](../SPEC.md)
Capability index: [`CAPABILITY-MAP.md`](../CAPABILITY-MAP.md)

---

## Phase 0: Foundation & Demo Mode

### Task 1: Verify Rust toolchain, scaffold Tauri v2 + React/TS/Tailwind v4, and add CI workflow
**Description:** Confirm `rustup` (MSVC toolchain), Visual Studio C++ Build Tools, and WebView2 are installed, then scaffold the Tauri v2 workspace with React 19, TypeScript (strict), Tailwind CSS v4, Vite 6, Zustand, Vitest, and a baseline GitHub Actions CI workflow running frontend and Rust checks.

**Acceptance criteria:**
- [x] `npm run tauri dev` launches a transparent frameless Tauri v2 window rendering the React app. *(Binary built cleanly via `cargo build`; run `npm run tauri dev` locally to visually confirm.)*
- [x] `src-tauri/src/` and `src/modules/` folder skeleton matches `CAPABILITY-MAP.md` module IDs.
- [x] `.github/workflows/ci.yml` runs `lint`, `typecheck`, `vitest`, `cargo fmt --check`, `cargo clippy -D warnings`, and `cargo test`.

**Verification:**
- [x] Tests pass: `npm run test -- --run; cargo test --manifest-path src-tauri/Cargo.toml`
- [x] Lint/types pass: `npm run typecheck; npm run lint; cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings`
- [ ] Manual check: Launch `npm run tauri dev` and verify transparent window renders cleanly.

**Dependencies:** None (requires local Rust `rustup` + MSVC Build Tools installation)

**Files likely touched:**
- `package.json`
- `vite.config.ts`
- `src-tauri/Cargo.toml`
- `src-tauri/tauri.conf.json`
- `.github/workflows/ci.yml`

**Estimated scope:** Medium (5 files + generated scaffold)

---

### Task 2: Build CSS-variable theme presets and Demo / Sandbox Mode harness
**Description:** Implement the `--poe-*` CSS custom property architecture with both built-in presets (**PoE 2 Native Dark** default and **Clean Minimal Dark**), tabular numeral typography helpers, and a Demo Mode shell with a sample-backdrop toggle so all widgets can be designed and verified without PoE 2 installed.

**Acceptance criteria:**
- [ ] Both `data/themes/poe2-native-dark.json` and `data/themes/clean-minimal-dark.json` load and apply instantly via CSS custom properties.
- [ ] Demo Mode displays an optional dark game-like backdrop and floating control pill to switch themes and simulate overlay states.
- [ ] Vitest unit tests confirm theme JSON validation and token application.

**Verification:**
- [ ] Tests pass: `npm run test -- --run`
- [ ] Build succeeds: `npm run build`
- [ ] Manual check: Toggle between PoE 2 Native Dark and Clean Minimal Dark in Demo Mode and confirm crisp contrast over dark/bright backgrounds.

**Dependencies:** Task 1

**Files likely touched:**
- `data/themes/poe2-native-dark.json`
- `data/themes/clean-minimal-dark.json`
- `src/index.css`
- `src/modules/overlay-shell/DemoToolbar.tsx`
- `tests/themes.test.ts`

**Estimated scope:** Medium (5 files)

---

### Checkpoint 1: Foundation (After Tasks 1–2)
- [ ] `npm run typecheck`, `npm run lint`, `npm run test -- --run`, and `cargo test` all pass.
- [ ] App launches in Demo Mode and toggles cleanly between both built-in themes.
- [ ] Review window look & feel with user before starting Phase 1.

---

## Phase 1: Overlay Shell (`overlay-shell`)

### Task 3: Implement `WindowTracker` trait and Win32 PoE 2 bounds/focus monitor
**Description:** Create an OS-agnostic `WindowTracker` trait in Rust with a `#[cfg(windows)]` implementation that locates the PoE 2 client window, computes DPI-accurate client bounds, tracks foreground focus, and emits `overlay://window-state` events to auto-hide on Alt-Tab.

**Acceptance criteria:**
- [ ] Overlay resizes/positions accurately over PoE 2 in both Windowed Fullscreen and Windowed modes (and respects DPI scaling).
- [ ] When PoE 2 loses focus (and Demo Mode is off), the overlay hides automatically; refocusing restores it.
- [ ] Unit tests using a mock `WindowTracker` verify state transitions (found/lost/Alt-Tab/Demo Mode override).

**Verification:**
- [ ] Tests pass: `cargo test --manifest-path src-tauri/Cargo.toml overlay_shell::window_tracker`
- [ ] Build succeeds: `cargo check --manifest-path src-tauri/Cargo.toml`
- [ ] Manual check: Test with a target window / PoE 2 across Alt-Tab and monitor move.

**Dependencies:** Task 1

**Files likely touched:**
- `src-tauri/src/overlay_shell/mod.rs`
- `src-tauri/src/overlay_shell/window_tracker.rs`
- `src-tauri/src/overlay_shell/win32.rs`
- `src-tauri/src/lib.rs`

**Estimated scope:** Medium (4 files)

---

### Task 4: Implement dynamic click-through hit-testing, `Esc` focus return, and global hotkeys
**Description:** Add OS-level `WS_EX_TRANSPARENT | WS_EX_LAYERED | WS_EX_NOACTIVATE` toggling driven by frontend-reported `HitRect[]`, register configurable global hotkeys (`Ctrl+D`, `Ctrl+E`, `Ctrl+Shift+D`, `Ctrl+Shift+L`), and wire `Esc` to dismiss active popups and return focus to PoE 2.

**Acceptance criteria:**
- [ ] Empty overlay areas are completely click-through; hovering a reported `HitRect` makes only that widget interactive.
- [ ] Pressing a registered hotkey emits `overlay://hotkey-triggered` with the corresponding action.
- [ ] Pressing `Esc` closes active popups, re-enables click-through, and restores foreground focus to PoE 2.

**Verification:**
- [ ] Tests pass: `cargo test --manifest-path src-tauri/Cargo.toml overlay_shell::hit_test`
- [ ] Build succeeds: `cargo check --manifest-path src-tauri/Cargo.toml`
- [ ] Manual check: Verify desktop icons/game behind transparent regions receive clicks while a test floating panel receives clicks cleanly; verify `Esc` hands control back.

**Dependencies:** Task 3

**Files likely touched:**
- `src-tauri/src/overlay_shell/hit_test.rs`
- `src-tauri/src/overlay_shell/hotkeys.rs`
- `src/lib/ipc.ts`
- `src/modules/overlay-shell/useHitRects.ts`

**Estimated scope:** Medium (4 files)

---

### Task 5: Build draggable/pinnable widget layout engine and JSON settings persistence
**Description:** Implement `settings.json` and `layout.json` persistence in the Tauri app data directory, plus a React Edit Layout mode supporting drag-and-drop repositioning, pinning, opacity/scale sliders, and viewport bounds clamping.

**Acceptance criteria:**
- [ ] Widgets drag smoothly in Edit Layout mode, clamp inside viewport bounds, and persist position/pin/opacity/scale across app restarts.
- [ ] `get_settings`/`update_settings` and `get_layouts`/`save_layouts` IPC commands validate input and recover gracefully from corrupt JSON.
- [ ] Vitest tests cover bounds clamping and layout serialization.

**Verification:**
- [ ] Tests pass: `npm run test -- --run; cargo test --manifest-path src-tauri/Cargo.toml overlay_shell::storage`
- [ ] Build succeeds: `npm run build`
- [ ] Manual check: Move a widget in Edit Layout mode, restart the app in Demo Mode, confirm position persists.

**Dependencies:** Task 2, Task 4

**Files likely touched:**
- `src-tauri/src/overlay_shell/storage.rs`
- `src/modules/overlay-shell/WidgetFrame.tsx`
- `src/modules/overlay-shell/EditLayoutOverlay.tsx`
- `src/lib/store.ts`
- `tests/layout.test.ts`

**Estimated scope:** Medium (5 files)

---

### Checkpoint 2: Overlay Shell (After Tasks 3–5)
- [ ] All tests pass and build succeeds cleanly.
- [ ] Click-through works reliably at 100%, 125%, and 150% Windows DPI scaling.
- [ ] Alt-Tab auto-hide, `Esc` focus return, and persistent widget positions verified.

---

## Phase 2: Item Parser (`item-parser`)

### Task 6: Implement ToS-safe `Ctrl+Alt+C` clipboard capture with save/restore and Demo fixture injector
**Description:** Build the clipboard capture pipeline that saves existing clipboard content, sends `Ctrl+Alt+C` (with one `Ctrl+C` fallback) when triggered by a hotkey, polls briefly for updated PoE 2 item text, and always restores the previous clipboard. Add Demo Mode fixture loading (`list_demo_fixtures`) so developers can inject items with one click.

**Acceptance criteria:**
- [ ] Existing clipboard text is restored intact after both successful capture and non-item timeout.
- [ ] Missing `Item Class:` header triggers a non-intrusive toast rather than an error crash.
- [ ] Demo Mode toolbar can inject any checked-in `fixtures/items/*.txt` item into the exact same hotkey pipeline.

**Verification:**
- [ ] Tests pass: `cargo test --manifest-path src-tauri/Cargo.toml item_parser::clipboard`
- [ ] Build succeeds: `cargo check --manifest-path src-tauri/Cargo.toml`
- [ ] Manual check: Copy `"hello world"`, press Price Check over empty space (and over a sample fixture), confirm clipboard still holds `"hello world"`.

**Dependencies:** Task 4

**Files likely touched:**
- `src-tauri/src/item_parser/mod.rs`
- `src-tauri/src/item_parser/clipboard.rs`
- `src-tauri/src/item_parser/fixtures.rs`
- `src/modules/overlay-shell/DemoToolbar.tsx`

**Estimated scope:** Medium (4 files)

---

### Task 7: Parse PoE 2 item header, rarity, item class, weapon DPS, and defense stats with real fixtures
**Description:** Add anonymized real PoE 2 clipboard fixtures under `fixtures/items/` (currency, normal, magic, rare, unique, gem, waystone) and implement section splitting plus header, rarity, stack, item level, quality, sockets, corruption, weapon DPS, and defense stat parsing.

**Acceptance criteria:**
- [ ] All header metadata fields populate accurately across every fixture in `fixtures/items/`.
- [ ] Weapon physical/elemental/chaos/total DPS and defense totals (Armour, Evasion, ES, Block, Spirit) compute accurately.
- [ ] Non-item text cleanly returns `ParseError::NotAnItem`.

**Verification:**
- [ ] Tests pass: `cargo test --manifest-path src-tauri/Cargo.toml item_parser::header`
- [ ] Build succeeds: `cargo check --manifest-path src-tauri/Cargo.toml`
- [ ] Manual check: Inspect parsed JSON output in Demo Mode for each fixture.

**Dependencies:** Task 6

**Files likely touched:**
- `fixtures/items/currency_divine.txt`
- `fixtures/items/unique_body.txt`
- `fixtures/items/rare_crossbow.txt`
- `fixtures/items/rare_ring_advanced.txt`
- `src-tauri/src/item_parser/header.rs`

**Estimated scope:** Medium (5 files)

---

### Task 8: Parse mod lines, `Ctrl+Alt+C` tier/prefix/suffix metadata, and open affix summary
**Description:** Extend the item parser to handle implicit, explicit, enchant, rune, desecrated, and corrupted mods; normalize numeric templates (e.g., `+# to maximum Life`); extract tier and prefix/suffix flags from `Ctrl+Alt+C` headers; and compute `AffixSlotSummary` (marking `is_estimated: true` when captured via plain `Ctrl+C`).

**Acceptance criteria:**
- [ ] Mod normalization accurately extracts numeric values and reusable template strings.
- [ ] Advanced `Ctrl+Alt+C` fixture yields exact `prefixes_used`, `suffixes_used`, and mod `tier` numbers.
- [ ] Plain `Ctrl+C` fallback still extracts mods and sets `affix_summary.is_estimated = true`.

**Verification:**
- [ ] Tests pass: `cargo test --manifest-path src-tauri/Cargo.toml item_parser`
- [ ] Build succeeds: `cargo check --manifest-path src-tauri/Cargo.toml`
- [ ] Manual check: Inject both advanced and plain rare fixtures in Demo Mode and inspect parsed mods.

**Dependencies:** Task 7

**Files likely touched:**
- `src-tauri/src/item_parser/affixes.rs`
- `src-tauri/src/item_parser/mod.rs`
- `src/types/contracts.ts`
- `src-tauri/tests/item_parser_fixtures.rs`

**Estimated scope:** Medium (4 files)

---

### Checkpoint 3: Item Parser (After Tasks 6–8)
- [ ] 100% pass rate on all `fixtures/items/*.txt` regression tests.
- [ ] Clipboard save/restore verified on Windows.
- [ ] Review parsed schema output with user before building market & compare UIs.

---

## Phase 3: Market Client & Currency Exchange (`market-client`, `currency-exchange`)

### Task 9: Build SQLite TTL cache, league discovery, and community aggregator client
**Description:** Implement the local `rusqlite` cache (`cache.db` in app data dir) with TTL expiration, active PoE 2 league discovery, and a `MarketDataProvider` trait backed by community aggregator feeds (currencies, uniques, 7d sparkline series) with stale-cache fallback on timeout/errors.

**Acceptance criteria:**
- [ ] Fresh aggregator data caches locally with configured TTLs (5 min currency, 10 min uniques, 1 h leagues).
- [ ] `AppSettings.league` defaults to `null` until chosen via the first-launch prompt.
- [ ] Network failure or HTTP 500 returns last cached entries with `isStale: true` instead of failing hard.
- [ ] Mocked HTTP tests verify JSON decoding, TTL expiry, and stale fallback behavior.

**Verification:**
- [ ] Tests pass: `cargo test --manifest-path src-tauri/Cargo.toml market_client::cache`
- [ ] Build succeeds: `cargo check --manifest-path src-tauri/Cargo.toml`
- [ ] Manual check: Fetch currency rates once, disconnect network, reload and verify `isStale: true` renders cached rates.

**Dependencies:** Task 1

**Files likely touched:**
- `src-tauri/src/market_client/mod.rs`
- `src-tauri/src/market_client/cache.rs`
- `src-tauri/src/market_client/aggregator.rs`
- `src-tauri/tests/market_cache_tests.rs`

**Estimated scope:** Medium (4 files)

---

### Task 10: Build first-launch challenge league selector prompt
**Description:** Create a compact `LeaguePromptModal` shown automatically when `AppSettings.league === null`, populated via `get_leagues()` (with offline/fallback entries if unreachable). Selecting a league persists it to `settings.json` and unlocks market features; users can change it later from Settings.

**Acceptance criteria:**
- [ ] When `settings.league` is `null`, the modal opens once on launch and reports its `HitRect` so it is clickable over the overlay.
- [ ] Selecting a league saves `settings.league` via `update_settings` and dismisses the modal across future launches.
- [ ] Offline failure still offers a clear fallback option and retry button without blocking Demo Mode.

**Verification:**
- [ ] Tests pass: `npm run test -- --run`
- [ ] Build succeeds: `npm run build`
- [ ] Manual check: Clear `league` in `settings.json`, launch app, select a league, restart and verify prompt does not reappear.

**Dependencies:** Task 5, Task 9

**Files likely touched:**
- `src/modules/overlay-shell/LeaguePromptModal.tsx`
- `src/App.tsx`
- `tests/league-prompt.test.ts`

**Estimated scope:** Small (3 files)

---

### Task 11: Build Currency Exchange popup converter, 7d sparklines, and new-player tooltips
**Description:** Implement `convert_currency` backend logic, bundle `data/currency-tooltips.json` with plain-English explanations of common PoE 2 currencies (Exalted, Divine, Chaos, Regal, Alchemy, Orb of Annulment, etc.), and build the interactive Currency Exchange popup (`Ctrl+E`) with swap button, inline SVG 7-day sparklines, staleness badge, and hover tooltips.

**Acceptance criteria:**
- [ ] Converting any pair bidirectionally produces accurate Exalted/Divine normalized values and handles `0`/empty input cleanly.
- [ ] Each currency displays a 7-day sparkline and `%` change plus a plain-English tooltip explaining what it does.
- [ ] Stale cache badge clearly indicates offline/aged data.

**Verification:**
- [ ] Tests pass: `npm run test -- --run; cargo test --manifest-path src-tauri/Cargo.toml currency_exchange`
- [ ] Build succeeds: `npm run build`
- [ ] Manual check: Open Currency Exchange popup (`Ctrl+E` or Demo button), convert Divine ↔ Exalted, hover tooltips.

**Dependencies:** Task 5, Task 9, Task 10

**Files likely touched:**
- `data/currency-tooltips.json`
- `src-tauri/src/currency_exchange/mod.rs`
- `src/modules/currency-exchange/CurrencyConverterPopup.tsx`
- `src/modules/currency-exchange/Sparkline.tsx`
- `tests/currency-converter.test.ts`

**Estimated scope:** Medium (5 files)

---

### Task 12: Add optional pinned Currency Rate Ticker HUD widget
**Description:** Build a compact, draggable, pinnable Currency Rate Ticker widget that sits unobtrusively on screen displaying user-selected pairs (default `Divine / Exalted`, `Chaos / Exalted`), 7d delta pill, and quick-click to open the full converter popup.

**Acceptance criteria:**
- [ ] Ticker respects Edit Layout drag, pin, opacity, and scale controls and registers its `HitRect` cleanly.
- [ ] Hovering shows quick tooltip; clicking opens the Currency Converter preloaded to that pair.
- [ ] Non-hovered space around the ticker remains click-through.

**Verification:**
- [ ] Tests pass: `npm run test -- --run`
- [ ] Build succeeds: `npm run build`
- [ ] Manual check: Pin ticker to top-right in Edit Layout mode, confirm clicks pass through everywhere except the ticker itself.

**Dependencies:** Task 11

**Files likely touched:**
- `src/modules/currency-exchange/CurrencyTickerWidget.tsx`
- `src/App.tsx`
- `tests/currency-ticker.test.ts`

**Estimated scope:** Small (3 files)

---

### Checkpoint 4: Market Client & Currency Exchange (After Tasks 9–12)
- [ ] Cached currency lookup completes in `< 100 ms`.
- [ ] First-launch challenge league prompt saves selection and does not repeat.
- [ ] Offline stale-cache indicator verified.
- [ ] Pinned ticker + converter popup verified in Demo Mode.

---

## Phase 4: Price Check (`price-check`)

### Task 13: Implement official PoE 2 Trade API client with dynamic `X-Rate-Limit-*` compliance
**Description:** Add the `/api/trade2` HTTP client (stat ID map cache, `/search/{league}`, `/fetch/{ids}`) with a dynamic rate-limiter that parses `X-Rate-Limit-Rules`, `X-Rate-Limit-Ip`, `X-Rate-Limit-Ip-State`, and `Retry-After` on every response, emitting `overlay://rate-limit` countdown events instead of bursting.

**Acceptance criteria:**
- [ ] Polite `User-Agent` header is attached to every request; results cap at 10–12 listings per query.
- [ ] Rate limiter correctly delays or rejects before exceeding any multi-window rule (`hits:period:penalty`).
- [ ] Unit/integration tests with mocked responses verify `429 Retry-After` handling and zero tight retry loops.

**Verification:**
- [ ] Tests pass: `cargo test --manifest-path src-tauri/Cargo.toml market_client::trade2`
- [ ] Build succeeds: `cargo check --manifest-path src-tauri/Cargo.toml`
- [ ] Manual check: Run a single mocked rate-limit scenario confirming countdown event emits cleanly.

**Dependencies:** Task 9

**Files likely touched:**
- `src-tauri/src/market_client/rate_limiter.rs`
- `src-tauri/src/market_client/trade2.rs`
- `src-tauri/tests/rate_limiter_tests.rs`

**Estimated scope:** Small (3 files)

---

### Task 14: Build Instant Price Check popup for currencies and uniques
**Description:** Implement `lookup_instant_price` reading from the local aggregator cache to render an instant (`< 100 ms`) popup on `Ctrl+D` for currencies and uniques, showing median/min value, Exalted & Divine equivalents, 7d trend sparkline, liquidity, and an "Open on Trade Site" button.

**Acceptance criteria:**
- [ ] Currency and unique fixtures return cached pricing in `< 100 ms` with zero Trade API calls.
- [ ] Popup opens near cursor (clamped to viewport bounds), displays staleness badge if cached offline, and closes on `Esc`.
- [ ] Clicking "Open on Trade Site" opens the official PoE 2 trade URL via `tauri-plugin-opener`.

**Verification:**
- [ ] Tests pass: `npm run test -- --run; cargo test --manifest-path src-tauri/Cargo.toml price_check::instant`
- [ ] Build succeeds: `npm run build`
- [ ] Manual check: Trigger `Ctrl+D` on `currency_divine.txt` and `unique_body.txt` in Demo Mode.

**Dependencies:** Task 8, Task 11, Task 13

**Files likely touched:**
- `src-tauri/src/price_check/mod.rs`
- `src-tauri/src/price_check/instant.rs`
- `src/modules/price-check/InstantPriceCard.tsx`
- `src/modules/price-check/PriceCheckPopup.tsx`

**Estimated scope:** Medium (4 files)

---

### Task 15: Build Interactive Rare Item Price Check with mod filters and price histogram
**Description:** Extend `price_check` with Trade2 filter mapping (toggleable mod checkboxes with sensible min-value defaults, item class, ilvl/sockets/corrupted filters), outlier trimming, bucketed price histogram calculation, and rate-limit countdown display inside `PriceCheckPopup`.

**Acceptance criteria:**
- [ ] Users can toggle individual mods and tweak min values, then click "Search Trade" to query `/api/trade2` on demand.
- [ ] Results render a price distribution histogram, median/p25/p75 summary, top 10 listings, and an "Open on Trade Site" deep link.
- [ ] Rate-limit countdown displays clearly if throttled; existing results remain visible.

**Verification:**
- [ ] Tests pass: `npm run test -- --run; cargo test --manifest-path src-tauri/Cargo.toml price_check::filters`
- [ ] Build succeeds: `npm run build`
- [ ] Manual check: Trigger `Ctrl+D` on `rare_crossbow.txt` and `rare_ring_advanced.txt`, toggle filters, confirm histogram renders cleanly.

**Dependencies:** Task 14

**Files likely touched:**
- `src-tauri/src/price_check/filters.rs`
- `src-tauri/src/price_check/stats.rs`
- `src/modules/price-check/RareFilterPanel.tsx`
- `src/modules/price-check/PriceHistogram.tsx`
- `tests/price-histogram.test.ts`

**Estimated scope:** Medium (5 files)

---

### Checkpoint 5: Price Check (After Tasks 13–15)
- [ ] Instant lookup < 100 ms verified for currencies and uniques.
- [ ] Rare item filter toggles, histogram, and rate-limit UX verified.
- [ ] Live check in PoE 2 Windowed Fullscreen (if available) confirms zero stolen clicks and intact clipboard.

---

## Phase 5: Gear Compare (`gear-compare`)

### Task 16: Implement clipboard equipped-slot snapshots and stat diff / craftability engine
**Description:** Persist pinned equipped gear per slot (`weapon_main` through `ring_2`) locally as JSON, compute normalized stat deltas between equipped and candidate items, compare weapon DPS / defenses, and summarize open prefix/suffix craftability.

**Acceptance criteria:**
- [ ] Pinning or clearing a slot persists across restarts.
- [ ] `compare_item_to_slot` returns accurate per-stat deltas, weapon DPS delta, and prefix/suffix slot comparisons.
- [ ] Rust unit tests cover upgrades, downgrades, sidegrades, and missing-slot edge cases.

**Verification:**
- [ ] Tests pass: `cargo test --manifest-path src-tauri/Cargo.toml gear_compare`
- [ ] Build succeeds: `cargo check --manifest-path src-tauri/Cargo.toml`
- [ ] Manual check: Pin a weapon fixture to `weapon_main` and compare another fixture against it.

**Dependencies:** Task 5, Task 8

**Files likely touched:**
- `src-tauri/src/gear_compare/mod.rs`
- `src-tauri/src/gear_compare/snapshots.rs`
- `src-tauri/src/gear_compare/diff.rs`

**Estimated scope:** Small (3 files)

---

### Task 17: Add editable JSON stat-weight profiles and Gear Compare popup UI
**Description:** Ship `data/profiles/starter-balanced.json`, support creating/editing/importing stat-weight profiles, and build the `GearComparePopup` (`Ctrl+Shift+D`) displaying equipped-slot selector, `VerdictBadge` (Upgrade/Sidegrade/Downgrade), side-by-side stat delta table, and prefix/suffix craftability indicators.

**Acceptance criteria:**
- [ ] Editing a stat weight or switching profiles immediately updates the verdict and weighted score delta.
- [ ] Importing invalid JSON shows a clear inline validation error without overwriting existing profiles.
- [ ] Open prefix/suffix slots display clearly (with an "(estimated)" badge when captured via plain `Ctrl+C`).

**Verification:**
- [ ] Tests pass: `npm run test -- --run; cargo test --manifest-path src-tauri/Cargo.toml gear_compare::profiles`
- [ ] Build succeeds: `npm run build`
- [ ] Manual check: Open Gear Compare popup, pin an item, adjust Life weight, verify score/verdict updates live.

**Dependencies:** Task 16

**Files likely touched:**
- `data/profiles/starter-balanced.json`
- `src-tauri/src/gear_compare/profiles.rs`
- `src/modules/gear-compare/GearComparePopup.tsx`
- `src/modules/gear-compare/VerdictBadge.tsx`
- `tests/gear-compare.test.ts`

**Estimated scope:** Medium (5 files)

---

### Checkpoint 6: Gear Compare (After Tasks 16–17)
- [ ] Slot snapshots persist across restarts.
- [ ] Stat-weight edits and JSON profile import validated cleanly.
- [ ] Verdict badges and affix bars match both PoE 2 Native Dark and Clean Minimal Dark themes.

---

## Phase 6: Customization & v0.1 Release

### Task 18: Build Settings drawer (keybinds, league, themes, custom CSS, JSON bundle import/export)
**Description:** Create the unified Settings drawer accessible from the system tray and Edit Layout bar, allowing users to rebind hotkeys, select league & display currency, toggle Demo Mode, switch/import CSS-variable themes, edit custom CSS overrides, and export/import a single shareable JSON config bundle.

**Acceptance criteria:**
- [ ] Hotkey changes re-register cleanly and warn on duplicate bindings.
- [ ] Exported config bundle cleanly restores settings, widget layouts, custom CSS, and stat-weight profiles on import.
- [ ] Custom CSS applies live with a one-click "Reset Custom CSS" escape hatch.

**Verification:**
- [ ] Tests pass: `npm run test -- --run; cargo test --manifest-path src-tauri/Cargo.toml overlay_shell::bundle`
- [ ] Build succeeds: `npm run build`
- [ ] Manual check: Export config bundle, reset settings, re-import bundle, verify full restoration.

**Dependencies:** Task 5, Task 12, Task 15, Task 17

**Files likely touched:**
- `src-tauri/src/overlay_shell/bundle.rs`
- `src/modules/overlay-shell/SettingsDrawer.tsx`
- `src/modules/overlay-shell/ThemeEditor.tsx`
- `tests/settings-bundle.test.ts`

**Estimated scope:** Medium (4 files)

---

### Task 19: Configure unsigned Windows release pipeline, portable zip, SHA-256 checksums, and v0.1 sign-off
**Description:** Add `.github/workflows/release.yml` to build unsigned Windows NSIS installer + portable `.zip` artifacts with SHA-256 checksums on `v*` tags, configure Tauri v2 updater settings (public key placeholder documented in README until signing keys are created), and run full v0.1 verification against `SPEC.md` Section 10. Free OSS code signing (e.g., SignPath) is deferred to post-v0.1 / pre-v1.0.

**Acceptance criteria:**
- [ ] `npm run tauri build` succeeds locally on Windows producing installer and standalone executable artifacts.
- [ ] Release workflow publishes unsigned NSIS installer, portable `.zip`, SHA-256 checksums, and updater manifest on tag push.
- [ ] `README.md` documents installation, Windows SmartScreen note for unsigned v0.1 builds, hotkey defaults, and troubleshooting.

**Verification:**
- [ ] Tests & lints pass: `npm run typecheck; npm run lint; npm run test -- --run; cargo fmt --manifest-path src-tauri/Cargo.toml --check; cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings; cargo test --manifest-path src-tauri/Cargo.toml`
- [ ] Production build succeeds: `npm run tauri build`
- [ ] Manual check: Install and run the built release binary; measure idle RAM (`< 100 MB`) and idle CPU (`< 1%`).

**Dependencies:** Task 18

**Files likely touched:**
- `.github/workflows/release.yml`
- `src-tauri/tauri.conf.json`
- `README.md`

**Estimated scope:** Small (3 files)

---

### Final Checkpoint: v0.1 MVP Complete (After Task 19)
- [ ] All `SPEC.md` Section 10 success criteria verified.
- [ ] Clean CI build and release artifacts ready for first GitHub Release (`v0.1.0`).

---

## v0.2 Backlog (Post-v0.1 — Not Started)
- **`mod-explainer`:** Plain-English mod, keyword, and crafting orb explainer backed by community-editable JSON explainer packs.
- **`plugin-runtime`:** Sandboxed community widget plugin API with declarative permissions.
- **PoB2 / Character Import:** Auto-populate equipped slots and build stat weights.
- **Optional GGG Login/Session:** Higher personal Trade API rate limits & optional character sync.
- **Linux AppImage Build:** Linux `WindowTracker` (X11 + documented Wayland notes) and release job.
