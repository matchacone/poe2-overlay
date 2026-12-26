# Spec: poe2-overlay (v0.1 Core Loop MVP)

Status: **Approved**
Capability index: [`CAPABILITY-MAP.md`](./CAPABILITY-MAP.md)

---

## 1. Objective

Build **`poe2-overlay`** *(working title)*: an open-source, lightweight, ToS-safe, local-first desktop overlay for **Path of Exile 2** tailored to **new players** and **open-source customizers**.

### Primary User Stories
1. As a PoE 2 player in **Windowed Fullscreen** or **Windowed** mode, I want the overlay to track my game window automatically, hide when I Alt-Tab, and remain completely click-through during combat so it never steals inputs.
2. As a new player, I want to hover an item and press a hotkey (e.g., `Ctrl+D`) to instantly see its market value—using cached community prices for currencies/uniques and filtered Trade API queries for rares—without manually typing mods on the trade website.
3. As a player trading or crafting, I want a fast currency converter with 7-day trend sparklines, an optional pinned rate ticker widget, and plain-English "What does this currency do?" tooltips.
4. As a new player evaluating drops, I want to snapshot my equipped item per slot via clipboard (`Ctrl+C`) and compare any new item side-by-side with stat diffs, mod tiers, open prefix/suffix craftability, and editable stat-weight profiles.
5. As an open-source user or contributor, I want drag-and-drop widget layout editing, CSS-variable themes (**PoE 2 Native Dark** and **Clean Minimal Dark**), shareable JSON configs/stat-weight profiles, and a **Demo/Sandbox Mode** to test and customize everything without PoE 2 running.

### Explicit Non-Goals (v0.1)
- Exclusive Fullscreen support (requires forbidden DLL/DirectX/Vulkan injection).
- Reading PoE 2 process memory, network packets, or automating gameplay actions (flasks, movement, auto-trading, auto-whisper macros).
- Running any custom backend server, telemetry, crash-reporting upload, or mandatory login.
- Full Path of Building 2 (PoB2) import, GGG OAuth login, `Client.txt` parsing, Mod Explainer packs, and third-party JS/CSS plugin execution (deferred to v0.2).

---

## 2. Assumptions

1. **Operating System:** Windows 10 (21H2+) and Windows 11 are the primary v0.1 targets; OS-specific windowing, focus, and hotkey hooks sit behind Rust traits so Linux support (X11 first, Wayland documented limitations) can be added later without refactoring business logic.
2. **Display Mode:** PoE 2 runs in **Windowed Fullscreen (Borderless)** or **Windowed** mode. Exclusive fullscreen is explicitly unsupported.
3. **Game Language:** v0.1 parses English PoE 2 clipboard text (`Ctrl+Alt+C` preferred for advanced mod tiers/flags, with `Ctrl+C` fallback). Parser rules are data-driven to support localization later.
4. **League Selection:** Active PoE 2 leagues are auto-discovered from the Trade API/aggregator feeds. On first launch (`AppSettings.league === null`), the user is prompted once via a compact `LeaguePromptModal` to select their challenge league, which is saved in `settings.json` and can be changed anytime in Settings (with cached/fallback options if offline).
5. **Authentication & Privacy:** The app runs 100% unauthenticated and local-first out of the box with zero telemetry. Optional GGG session/auth support is reserved for v0.2.
6. **External APIs:** Community aggregators (`poe2scout` / `poe.ninja` endpoints) serve cached bulk currency/unique prices; the official PoE 2 Trade API (`https://www.pathofexile.com/api/trade2/...`) serves live rare-item searches on explicit user action. Exact third-party endpoint adapters are isolated behind a `MarketDataProvider` trait in `market-client` so schema changes only touch one adapter.
7. **Working Environment:** Node.js `v22.14.0` and npm `11.6.2` are installed; `rustc`/`cargo` (via `rustup` MSVC toolchain) must be installed locally before Task 1 scaffolding.

*→ Correct any assumption above before approving this spec.*

---

## 3. Tech Stack

### Desktop & Rust Backend (`src-tauri/`)
| Component | Choice | Purpose |
|---|---|---|
| Shell & IPC | **Tauri v2** (`tauri`, `tauri-plugin-global-shortcut`, `tauri-plugin-updater`, `tauri-plugin-opener`, `tauri-plugin-dialog`) | Transparent overlay window, IPC commands/events, global hotkeys, updater, safe external URL opening |
| Async Runtime | `tokio` (multi-threaded) | Background polling, HTTP clients, debounced hit-testing |
| HTTP Client | `reqwest` (`rustls-tls`, `json`, `gzip`) | Aggregator feeds & official PoE 2 Trade API with explicit `User-Agent` |
| Serialization | `serde`, `serde_json` | IPC payloads, JSON settings/layouts/themes/profiles |
| Local Cache | `rusqlite` (`bundled`) | Fast local TTL cache for currencies, uniques, 7d history, and league metadata |
| Clipboard | `arboard` | Cross-platform clipboard read/write & restore |
| Windows APIs | `windows` crate (behind `#[cfg(windows)]` trait impl) | PoE 2 HWND lookup, client-rect DPI bounds, foreground tracking, `WS_EX_TRANSPARENT` / `WS_EX_LAYERED` / `WS_EX_NOACTIVATE`, `SendInput` for `Ctrl+Alt+C` |
| Errors & Logs | `thiserror`, `tracing`, `tracing-subscriber` | Typed errors mapped to IPC DTOs; local rotating debug logs (never uploaded) |

### Frontend (`src/`)
| Component | Choice | Purpose |
|---|---|---|
| Framework | **React 19** + **TypeScript 5** (strict) | Overlay canvas, popups, HUD widgets, Settings drawer |
| Styling | **Tailwind CSS v4** + CSS Custom Properties | Themeable **PoE 2 Native Dark** and **Clean Minimal Dark** presets |
| Build Tool | **Vite 6** | Fast HMR & optimized WebView2 bundle |
| State Management | **Zustand** | Lightweight client store synced with Tauri commands/events |
| Icons & Charts | `lucide-react` + lightweight inline SVG sparklines | Minimal bundle size, crisp vector UI |
| Testing | **Vitest** + `@testing-library/react` | Frontend unit & component tests |

---

## 4. Commands

Once Task 1 scaffolds the Tauri v2 workspace, these exact commands govern development and CI:

```powershell
# Development (launches Vite HMR + Tauri overlay window)
npm run tauri dev

# Frontend checks
npm run typecheck
npm run lint
npm run test -- --run

# Frontend production build
npm run build

# Rust checks & tests
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml

# Desktop production build (Windows NSIS installer + portable artifacts)
npm run tauri build
```

---

## 5. Project Structure

Backend (`src-tauri/src/`) and frontend (`src/modules/`) mirror the module IDs in [`CAPABILITY-MAP.md`](./CAPABILITY-MAP.md):

```text
poe2-overlay/
├── CAPABILITY-MAP.md
├── SPEC.md
├── README.md
├── LICENSE
├── .github/
│   └── workflows/
│       ├── ci.yml                  # Lint, typecheck, clippy, fmt, unit tests
│       └── release.yml             # Windows NSIS + portable zip + updater manifest
├── data/
│   ├── themes/
│   │   ├── poe2-native-dark.json   # Default CSS-variable preset
│   │   └── clean-minimal-dark.json # Secondary CSS-variable preset
│   ├── profiles/
│   │   └── starter-balanced.json   # Default stat-weight profile for new players
│   └── currency-tooltips.json      # Plain-English "What does this currency do?" copy
├── fixtures/
│   └── items/                      # Anonymized real PoE 2 clipboard text fixtures
│       ├── currency_divine.txt
│       ├── unique_body.txt
│       ├── rare_crossbow.txt
│       └── rare_ring_advanced.txt
├── src/
│   ├── main.tsx
│   ├── App.tsx                     # Root transparent canvas + mode router
│   ├── index.css                   # Tailwind v4 + CSS variable base tokens
│   ├── lib/
│   │   ├── ipc.ts                  # Typed invoke()/listen() wrappers
│   │   └── store.ts                # Zustand store
│   ├── types/
│   │   └── contracts.ts            # TS mirror of Rust IPC DTOs
│   └── modules/
│       ├── overlay-shell/          # Canvas, Edit Layout mode, Settings drawer, Demo bar
│       ├── price-check/            # Instant & Rare Price Check popups, histogram
│       ├── currency-exchange/      # Converter popup, sparklines, pinned ticker widget
│       └── gear-compare/           # Slot snapshot bar, diff view, weight editor
├── src-tauri/
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   └── src/
│       ├── main.rs
│       ├── lib.rs                  # Tauri builder, state wiring, command registration
│       ├── error.rs                # AppError -> serializable IpcError
│       ├── overlay_shell/          # WindowTracker trait, win32 impl, hit-test loop, hotkeys, store
│       ├── item_parser/            # Clipboard capture + PoE 2 text & affix parser
│       ├── market_client/          # SQLite cache, aggregator adapters, Trade2 client + rate limiter
│       ├── price_check/            # Filter builder, outlier stats, trade URL builder
│       ├── currency_exchange/      # Conversion math, tooltip loader, sparkline series
│       └── gear_compare/           # Slot snapshots, stat diff, craftability, weight scorer
├── tests/                          # Vitest frontend unit/component tests
└── tasks/
    ├── plan.md
    └── todo.md
```

---

## 6. Architecture & Interface Contracts

### 6.1 Windowing, Bounds Sync & Click-Through Hit-Testing
- **Overlay Window Configuration:** Single borderless, transparent, always-on-top, non-taskbar, shadowless Tauri window (`transparent: true`, `decorations: false`, `alwaysOnTop: true`, `skipTaskbar: true`, `resizable: false`).
- **Bounds Sync:** `WindowTracker` polls at `250 ms` (or faster `WinEventHook` for focus/move in v0.1 polish) for the PoE 2 window (`Path of Exile 2` window class `POEWindowClass` / executable `PathOfExileSteam.exe` / `PathOfExile.exe` — configurable). The overlay matches the PoE 2 **client area** in physical pixels converted accurately across per-monitor DPI scaling.
- **Auto-Hide on Alt-Tab:** When neither PoE 2 nor the overlay itself holds foreground focus (and Demo Mode is off), the overlay hides cleanly so it never renders over browsers or desktops.
- **Dynamic Click-Through (`WS_EX_TRANSPARENT`):**
  - Default gameplay state: OS-level click-through enabled (`WS_EX_TRANSPARENT | WS_EX_LAYERED`) and `WS_EX_NOACTIVATE` so clicking anywhere in empty overlay space hits PoE 2 directly with zero focus loss.
  - The frontend reports active interactive rectangles (`HitRect[]`, normalized to logical overlay pixels) whenever widgets/popups mount, move, or resize.
  - A lightweight cursor sampler checks cursor coordinates against `HitRect[]` every `30–50 ms` (only while overlay is visible):
    - Cursor enters a pinned widget, open popup, or Edit Layout mode is active → click-through **disabled** so the user can hover, click, scroll, or drag.
    - Cursor leaves all `HitRect[]` (and no modal popup requires focus) → click-through **re-enabled** immediately.
  - Pressing **`Esc`** closes the active popup / exits Edit Layout mode, re-enables click-through, and explicitly restores foreground focus to PoE 2's `HWND`.
- **Demo / Sandbox Mode:** Toggleable from the system tray or Settings; opens the overlay against the primary monitor (or a resizable preview frame with an optional dark game-like backdrop) and provides a sample-item toolbar so developers and contributors can test every workflow without PoE 2 running.

### 6.2 ToS-Safe Clipboard Capture Pipeline
Triggered only by an explicit user hotkey (default `Ctrl+D` price check, `Ctrl+Shift+D` gear compare, `Ctrl+E` currency converter):
1. Verify PoE 2 is focused (or Demo Mode is active).
2. Read and save the current clipboard text (best-effort) via `arboard`.
3. Write a temporary sentinel token or track previous hash/text.
4. Wait briefly for modifier keys to settle if needed, then send **`Ctrl+Alt+C`** (via `SendInput` on Windows) to copy full PoE 2 item data including mod tiers and prefix/suffix tags.
5. Poll clipboard every `15 ms` up to `200 ms` until text changes. If unchanged (or missing PoE 2 header `Item Class:`), retry once with **`Ctrl+C`**.
6. Parse the clipboard text via `item_parser::parse_item(&raw_text)`.
7. Restore the saved previous clipboard text in a `finally`/drop guard (with a brief `40 ms` yield only if needed to avoid racing PoE 2).
8. Emit the parsed item result to the triggered overlay module (or show a subtle non-intrusive toast if no item was under the cursor).

### 6.3 Core Data Schemas (Rust / TypeScript Contract)

#### `ParsedItem` (`item-parser`)
```rust
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ItemRarity {
    Normal,
    Magic,
    Rare,
    Unique,
    Currency,
    Gem,
    Waystone,
    DivinationCard,
    Unknown,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ModKind {
    Implicit,
    Explicit,
    Enchant,
    Rune,
    Desecrated,
    Corrupted,
    GrantedSkill,
    Unknown,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemMod {
    pub raw_text: String,
    pub normalized_template: String, // e.g. "+# to maximum Life"
    pub values: Vec<f64>,
    pub kind: ModKind,
    pub is_prefix: Option<bool>,     // Some(true)=Prefix, Some(false)=Suffix, None=Unknown
    pub tier: Option<u8>,            // Parsed from Ctrl+Alt+C header (e.g. P1 -> 1)
    pub mod_family: Option<String>,  // e.g. "Life", "FireResistance"
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AffixSlotSummary {
    pub prefixes_used: u8,
    pub prefixes_max: u8,            // Usually 3 for Rare equipment
    pub suffixes_used: u8,
    pub suffixes_max: u8,            // Usually 3 for Rare equipment
    pub is_estimated: bool,          // True if captured via Ctrl+C without tier headers
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponStats {
    pub physical_dps: f64,
    pub elemental_dps: f64,
    pub chaos_dps: f64,
    pub total_dps: f64,
    pub crit_chance: f64,
    pub attacks_per_second: f64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DefenseStats {
    pub armour: Option<u32>,
    pub evasion: Option<u32>,
    pub energy_shield: Option<u32>,
    pub block_chance: Option<u8>,
    pub spirit: Option<u32>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedItem {
    pub raw_text: String,
    pub item_class: String,
    pub rarity: ItemRarity,
    pub name: Option<String>,
    pub base_type: String,
    pub item_level: Option<u16>,
    pub quality: Option<u8>,
    pub stack_size: Option<(u32, u32)>,
    pub sockets: u8,
    pub corrupted: bool,
    pub unidentified: bool,
    pub advanced_data_present: bool, // True when Ctrl+Alt+C metadata was parsed
    pub weapon_stats: Option<WeaponStats>,
    pub defense_stats: Option<DefenseStats>,
    pub mods: Vec<ItemMod>,
    pub affix_summary: Option<AffixSlotSummary>,
}
```

#### Market, Price Check & Currency Exchange DTOs (`market-client`, `price-check`, `currency-exchange`)
```typescript
export interface CurrencyAmount {
  currency: string;      // canonical id e.g. "exalted", "divine", "chaos"
  amount: number;
}

export interface CurrencyRate {
  id: string;
  name: string;
  iconUrl?: string;
  category: string;
  exaltedValue: number;  // Normalized unit price for PoE 2
  divineValue: number;
  change7dPct: number;
  sparkline7d: number[]; // Ordered oldest -> newest
  liquidity?: number;
  updatedAt: string;     // ISO-8601
  source: string;        // e.g. "poe2scout" | "poe.ninja"
  isStale: boolean;
}

export interface PriceFilterSelection {
  statId?: string;
  label: string;
  enabled: boolean;
  min?: number;
  max?: number;
  kind: 'pseudo' | 'explicit' | 'implicit' | 'property';
}

export interface PriceListing {
  price: CurrencyAmount;
  exaltedEquivalent: number;
  indexedAt: string;
  accountName: string;
  whisperAvailable: boolean;
}

export interface PriceHistogramBucket {
  label: string;
  minExalted: number;
  maxExalted: number;
  count: number;
}

export interface PriceCheckResult {
  source: 'aggregator-cache' | 'trade2-live';
  league: string | null; // null on first launch -> triggers LeaguePromptModal
  queryId?: string;
  tradeUrl?: string;
  totalListings: number;
  medianPrice?: CurrencyAmount;
  minPrice?: CurrencyAmount;
  p25Exalted?: number;
  p75Exalted?: number;
  listings: PriceListing[];
  histogram: PriceHistogramBucket[];
  fetchedAt: string;
  isStale: boolean;
  rateLimitNote?: string;
}
```

#### Gear Compare, Stat Weights & Customization DTOs (`gear-compare`, `overlay-shell`)
```typescript
export type EquipmentSlot =
  | 'weapon_main' | 'weapon_off' | 'helm' | 'body'
  | 'gloves' | 'boots' | 'belt' | 'amulet' | 'ring_1' | 'ring_2';

export interface GearSlotSnapshot {
  slot: EquipmentSlot;
  item: ParsedItem;
  savedAt: string;
}

export interface StatWeightProfile {
  id: string;
  name: string;
  description: string;
  version: number;
  /** Weight per unit of normalized stat (e.g. "+1 Life" = 1.0, "+1% Fire Res" = 1.2) */
  weights: Record<string, number>;
  /** Weight multiplier bonus per open affix slot */
  openPrefixValue: number;
  openSuffixValue: number;
}

export interface StatDelta {
  statKey: string;
  label: string;
  equippedValue: number;
  candidateValue: number;
  delta: number;
  weightedScoreDelta: number;
}

export interface GearDiffResult {
  slot: EquipmentSlot;
  profileId: string;
  equippedScore: number;
  candidateScore: number;
  totalDeltaScore: number;
  verdict: 'upgrade' | 'sidegrade' | 'downgrade';
  statDeltas: StatDelta[];
  affixComparison: {
    equipped: AffixSlotSummary | null;
    candidate: AffixSlotSummary | null;
  };
}

export interface WidgetLayout {
  id: string;
  enabled: boolean;
  pinned: boolean;
  x: number;
  y: number;
  width: number;
  height?: number;
  opacity: number;
  scale: number;
}

export interface AppSettings {
  league: string | null; // null on first launch -> triggers LeaguePromptModal
  demoMode: boolean;
  activeThemeId: string;
  activeProfileId: string;
  hotkeys: {
    priceCheck: string;      // default: "Ctrl+D"
    currencyExchange: string;// default: "Ctrl+E"
    gearCompare: string;     // default: "Ctrl+Shift+D"
    editLayout: string;      // default: "Ctrl+Shift+L"
  };
  tickerPairs: Array<[string, string]>; // e.g. [["divine", "exalted"], ["chaos", "exalted"]]
  displayCurrency: 'exalted' | 'divine';
  cacheTtlSeconds: {
    currency: number;        // default: 300 (5 min)
    uniques: number;         // default: 600 (10 min)
  };
  customCss: string;
}
```

### 6.4 Tauri IPC Contract
| Command (`invoke`) | Payload | Return | Module |
|---|---|---|---|
| `get_settings` | — | `AppSettings` | `overlay-shell` |
| `update_settings` | `AppSettings` | `AppSettings` | `overlay-shell` |
| `get_layouts` / `save_layouts` | `WidgetLayout[]` | `WidgetLayout[]` | `overlay-shell` |
| `set_hit_rects` | `HitRect[]` | `()` | `overlay-shell` |
| `set_overlay_interactive` | `{ interactive: boolean, returnFocus?: boolean }` | `()` | `overlay-shell` |
| `list_themes` / `import_theme_json` | — / `string` | `ThemePack[]` / `ThemePack` | `overlay-shell` |
| `export_config_bundle` / `import_config_bundle` | — / `string` | `string` / `()` | `overlay-shell` |
| `parse_item_text` | `{ rawText: string }` | `ParsedItem` | `item-parser` |
| `list_demo_fixtures` | — | `DemoFixture[]` | `item-parser` |
| `get_leagues` | `{ forceRefresh?: boolean }` | `LeagueInfo[]` | `market-client` |
| `get_currency_rates` | `{ league: string, forceRefresh?: boolean }` | `CurrencyRate[]` | `market-client` |
| `lookup_instant_price` | `{ league: string, item: ParsedItem }` | `PriceCheckResult \| null` | `price-check` |
| `search_trade_item` | `{ league: string, item: ParsedItem, filters: PriceFilterSelection[] }` | `PriceCheckResult` | `price-check` |
| `convert_currency` | `{ league: string, from: string, to: string, amount: number }` | `ConversionResult` | `currency-exchange` |
| `get_currency_tooltips` | — | `Record<string, CurrencyTooltip>` | `currency-exchange` |
| `get_slot_snapshots` / `pin_slot_snapshot` / `clear_slot_snapshot` | — / `{ slot, item }` / `{ slot }` | `GearSlotSnapshot[]` | `gear-compare` |
| `compare_item_to_slot` | `{ slot, candidate: ParsedItem, profileId: string }` | `GearDiffResult` | `gear-compare` |
| `list_stat_profiles` / `save_stat_profile` / `import_stat_profile` | — / `StatWeightProfile` / `string` | `StatWeightProfile[]` | `gear-compare` |

**Emitted Events (`listen`):**
- `overlay://hotkey-triggered` (`{ action: 'priceCheck' | 'currencyExchange' | 'gearCompare' | 'editLayout', item?: ParsedItem, error?: string }`)
- `overlay://window-state` (`{ gameFound: boolean, gameFocused: boolean, overlayVisible: boolean, demoMode: boolean, bounds: Rect }`)
- `overlay://rate-limit` (`{ bucket: string, retryAfterMs: number, remaining: number }`)
- `overlay://toast` (`{ level: 'info' | 'warn' | 'error', message: string }`)

### 6.5 Hybrid Market & Rate-Limit Strategy
1. **Local SQLite Cache (`cache.db` in app data dir):**
   - Stores leagues (TTL 1 hour), currency rates + 7d sparklines (TTL 5 min), unique prices (TTL 10 min), and trade stat-ID map (TTL 24 hours).
   - On network failure or timeout (`5 s`), returns cached data flagged `isStale: true` with a visible staleness badge rather than an empty error screen.
2. **Dynamic Official Trade API Rate Limiter (`/api/trade2`):**
   - Parses `X-Rate-Limit-Rules`, `X-Rate-Limit-Ip`, `X-Rate-Limit-Ip-State`, and `Retry-After` on **every** response (never hard-coded assumptions alone).
   - Uses a token/window tracker per rule (`hits:period:penalty`). If a request would hit a limit, it **waits or returns a structured `rate-limit` status** with a countdown to the UI — never retries in a tight loop.
   - Identifies itself with a polite, transparent `User-Agent`: `poe2-overlay/0.1.0 (+https://github.com/<owner>/poe2-overlay)`.
   - Fetches at most the top 10–12 listing IDs per query (single `/fetch` call) for fast results and minimal API load.
3. **Resilience:** No auto-polling `/api/trade2` in the background; live trade queries fire **only** on explicit user trigger or filter apply.

### 6.6 Visual & Theme Architecture
Two built-in presets defined purely via CSS custom properties (`--poe-*`), swappable at runtime with optional user `customCss`:
- **`poe2-native-dark` (Default):** Obsidian/charcoal translucent surfaces (`#0d0e11e8`, `#16181df2`), subtle bronze/gold borders & highlights (`#c9a25e`, `#e3c382`), muted crimson alerts (`#b84a45`), emerald upgrade indicators (`#4fa87a`), off-white readable text (`#eae4d7` primary, `#a49f93` muted). Font stack: crisp UI sans (`"Inter", "Segoe UI", system-ui, sans-serif`) with tabular numerals (`font-variant-numeric: tabular-nums`) for prices and diffs, plus optional serif accent for item headers.
- **`clean-minimal-dark` (Preset):** Neutral slate surfaces (`#111317e8`, `#1b1f27f2`), cool hairlines (`#2c3340`), restrained sky/slate accents (`#7ba4d9`), minimal ornament.

---

## 7. Code Style

### Rust (`src-tauri/src/`)
- Follow `rustfmt` defaults and `cargo clippy -- -D warnings`.
- Use `thiserror` for typed module errors; convert to serializable `IpcError { code, message }` at the Tauri command boundary. Never `.unwrap()` on untrusted clipboard or HTTP payloads.
- Isolate OS-specific code behind traits (`WindowTracker`, `HotkeySender`) with `#[cfg(windows)]` implementations and pure mock implementations for unit tests.

```rust
// src-tauri/src/item_parser/affixes.rs
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ParseError {
    #[error("clipboard does not contain a PoE 2 item (missing 'Item Class:' header)")]
    NotAnItem,
    #[error("unsupported or truncated item block: {0}")]
    MalformedHeader(String),
}

/// Counts used vs. available prefix/suffix slots from parsed mod metadata.
pub fn summarize_affixes(mods: &[ItemMod], is_rare: bool, advanced: bool) -> AffixSlotSummary {
    let prefixes_used = mods.iter().filter(|m| m.is_prefix == Some(true)).count() as u8;
    let suffixes_used = mods.iter().filter(|m| m.is_prefix == Some(false)).count() as u8;
    let max_per_side = if is_rare { 3 } else { 1 };
    AffixSlotSummary {
        prefixes_used,
        prefixes_max: max_per_side,
        suffixes_used,
        suffixes_max: max_per_side,
        is_estimated: !advanced,
    }
}
```

### TypeScript / React (`src/`)
- Strict TypeScript (`strict: true`, no `any`).
- Functional components with focused hooks; all Tauri calls go through `src/lib/ipc.ts`.
- Keep CSS styling token-driven (`bg-[var(--poe-surface)]`, `text-[var(--poe-text)]`) so themes work without component edits.

```tsx
// src/modules/gear-compare/VerdictBadge.tsx
import type { GearDiffResult } from '@/types/contracts';

const VERDICT_STYLES: Record<GearDiffResult['verdict'], { label: string; className: string }> = {
  upgrade: {
    label: 'Upgrade',
    className: 'border-[var(--poe-good)]/40 bg-[var(--poe-good)]/15 text-[var(--poe-good)]',
  },
  sidegrade: {
    label: 'Sidegrade',
    className: 'border-[var(--poe-accent)]/40 bg-[var(--poe-accent)]/15 text-[var(--poe-accent)]',
  },
  downgrade: {
    label: 'Downgrade',
    className: 'border-[var(--poe-bad)]/40 bg-[var(--poe-bad)]/15 text-[var(--poe-bad)]',
  },
};

export function VerdictBadge({ verdict, delta }: { verdict: GearDiffResult['verdict']; delta: number }) {
  const style = VERDICT_STYLES[verdict];
  const sign = delta > 0 ? '+' : '';
  return (
    <span className={`inline-flex items-center gap-1.5 rounded border px-2 py-0.5 text-xs font-medium tabular-nums ${style.className}`}>
      <span>{style.label}</span>
      <span>{`${sign}${delta.toFixed(1)}`}</span>
    </span>
  );
}
```

---

## 8. Testing Strategy

| Level | Tooling | Location | Scope & Expectations |
|---|---|---|---|
| **Rust Unit Tests** | `cargo test` | `src-tauri/src/**/tests` & `src-tauri/tests/` | Real PoE 2 clipboard fixtures (`fixtures/items/*.txt`), DPS/affix math, currency conversion math, gear diff/scoring, SQLite TTL cache expiry, dynamic `X-Rate-Limit-*` header parser with simulated clock |
| **HTTP Integration (Mocked)** | `cargo test` + trait mocks / local mock server | `src-tauri/tests/market_client_tests.rs` | Verifies aggregator JSON decoding, stale-cache fallback on HTTP 500/timeout, `429 Retry-After` backoff, and zero burst violations |
| **Frontend Unit & Component** | `Vitest` + Testing Library | `tests/` | Layout drag/snap clamping, converter input edge cases, filter toggle state, histogram bucketing, theme variable switching, profile JSON validation |
| **Manual / Demo Mode E2E** | App in Demo Mode (no game) + Live PoE 2 checklist | `tasks/todo.md` checkpoints | Verify click-through pass-through over real Windows desktop/game, Alt-Tab auto-hide, `Esc` focus return, clipboard preservation before/after `Ctrl+Alt+C`, multi-monitor DPI scaling |

---

## 9. Boundaries

### Always
- Keep 100% ToS-safe operation: OS windowing, clipboard copy (with restore), and public rate-limited APIs only.
- Validate and sanitize all imported JSON configs, themes, and stat-weight profiles before applying.
- Keep `item-parser` deterministic with unit test fixtures for every new PoE 2 item format discovered.
- Run `npm run lint`, `npm run typecheck`, `npm run test -- --run`, `cargo fmt --check`, `cargo clippy -- -D warnings`, and `cargo test` before marking milestones complete.
- Keep `Cargo.lock` committed.

### Ask First
- Adding heavy dependencies (e.g., charting libraries, embedded scripting engines, background services) beyond the stack listed in Section 3.
- Changing IPC contract shapes, cache schema migrations, or default global hotkeys.
- Changing CI/CD release signing or GitHub Actions permissions.
- Sending any non-public HTTP header or adding optional GGG account authentication flows.

### Never
- Read or write PoE 2 process memory, hook DirectX/Vulkan, or inject DLLs.
- Automate gameplay inputs (auto-flask, auto-move, auto-whisper, bulk trade macros).
- Add telemetry, analytics, crash-reporting uploads, or a mandatory hosted backend.
- Ignore or bypass GGG `X-Rate-Limit-*` / `Retry-After` headers.
- Commit secrets, session cookies (`POESESSID`), API keys, or local `.db` cache files.
- Silently swallow clipboard restoration failures or leave user clipboard wiped.

---

## 10. Success Criteria (v0.1 Done)

- **Performance:** Idle RAM footprint `< 100 MB` (WebView2 + Rust backend combined) and idle CPU `< 1%` when PoE 2 is focused with no open popup.
- **Latency:** Cached currency/unique price lookup renders in `< 100 ms`; rare Trade API query displays loading state immediately and respects parsed rate-limit headers with zero accidental 429 bursts.
- **Input Safety:** Zero stolen clicks on transparent regions during gameplay; `Esc` dismisses any popup and returns foreground focus to PoE 2 within `< 100 ms`.
- **Clipboard Integrity:** User clipboard text before triggering `Ctrl+D` is preserved intact after capture finishes (or fails).
- **Parser Accuracy:** 100% pass rate across all checked-in `fixtures/items/*.txt` covering currency, normal, magic, rare (with & without `Ctrl+Alt+C` metadata), unique, gem, and waystone items.
- **Offline/Stale Resilience:** With network disconnected, cached currency rates and Demo Mode continue functioning with a visible `Stale` badge rather than crashing.
- **Open-Source Readiness:** MIT licensed, clean CI pipeline, reproducible Windows NSIS installer + portable `.zip` release build, and working Demo Mode usable without PoE 2 installed.

---

## 11. Resolved Decisions

1. **App Display Name & Repo Slug:** `poe2-overlay` (working name for v0.1).
2. **Default Global Hotkeys:** `Ctrl+D` (Price Check), `Ctrl+E` (Currency Exchange), `Ctrl+Shift+D` (Gear Compare), `Ctrl+Shift+L` (Edit Layout).
3. **First-Launch League Selection:** Prompt the user once on first launch via `LeaguePromptModal` (populated by `get_leagues()`, with offline fallback) to select their challenge league. Stored in `settings.json` and changeable anytime in Settings.
4. **Windows Code Signing:** Ship unsigned v0.1 releases on GitHub Releases with SHA-256 checksums and a clear Windows SmartScreen note in `README.md`. Evaluate free open-source code signing (e.g., SignPath) before v1.0.
