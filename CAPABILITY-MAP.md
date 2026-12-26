# Capability Map: poe2-overlay

Status: **Draft — Pending Approval**

This map defines the independently testable modules of `poe2-overlay`, their stable kebab-case module IDs, acyclic dependency direction, interface ownership, and build order. Module directories under `src-tauri/src/` and `src/modules/` map 1:1 to these IDs.

| Module id | Release | Responsibility | Depends on |
|---|---|---|---|
| `overlay-shell` | v0.1 | Transparent always-on-top window lifecycle, PoE 2 window bounds/focus tracking (Win32 impl + Linux-ready trait), dynamic `WS_EX_TRANSPARENT` click-through hit-testing, global hotkeys, Edit Layout drag/pin engine, Demo Mode toggle, CSS-variable themes, settings/layout JSON persistence | — |
| `item-parser` | v0.1 | ToS-safe clipboard capture (`Ctrl+Alt+C` / `Ctrl+C` fallback with save & restore), Demo Mode fixture injector, PoE 2 clipboard text parser (rarity, item class, base, defenses, weapon DPS, sockets/runes, implicit/explicit mods, mod tiers, open prefix/suffix counts) | — |
| `market-client` | v0.1 | Local SQLite TTL cache, active league discovery, community aggregator client (`poe2scout` / `poe.ninja`) for currencies/uniques + 7d sparkline history, official PoE 2 Trade API (`/api/trade2`) client with dynamic `X-Rate-Limit-*` compliance | `item-parser` |
| `price-check` | v0.1 | Instant cached price lookup popup for currencies/uniques, interactive rare item price-check popup with mod filter toggles, price distribution histogram, outlier detection, and "Open on Trade Site" deep link | `overlay-shell`, `item-parser`, `market-client` |
| `currency-exchange` | v0.1 | Live currency pair converter popup, 7-day trend sparklines, "What does this currency do?" new-player tooltips, and optional pinned Currency Rate Ticker HUD widget | `overlay-shell`, `market-client` |
| `gear-compare` | v0.1 | Zero-setup clipboard equipped-slot snapshots, side-by-side stat diff engine, mod tier & open prefix/suffix craftability breakdown, editable/importable JSON stat-weight profiles, and Gear Compare popup UI | `overlay-shell`, `item-parser` |
| `mod-explainer` | v0.2 | Plain-English mod, keyword, and crafting orb explainer backed by community-editable JSON explainer packs, affix synergy highlights, and keep/craft/vendor guidance | `overlay-shell`, `item-parser` |
| `plugin-runtime` | v0.2 | Sandboxed community widget plugin loader for third-party JS/CSS bundles with declarative permission manifests and isolated lifecycle hooks | `overlay-shell` |

## Dependency Graph

```text
overlay-shell ────────────────────────┬───────────────┬──────────────┬───────────────┐
                                      │               │              │               │
item-parser ────┬─────────────────────┼───────┐       │              │               │
                │                     ▼       ▼       ▼              ▼               ▼
                └─► market-client ──► price-check   currency-exchange  gear-compare  mod-explainer [v0.2]
                                                                                     plugin-runtime [v0.2]
                                                                                     (depends only on overlay-shell)
```

*(Note: Arrows indicate dependency flow from provider → consumer. All edges are strictly acyclic.)*

## Interface Ownership

- **`overlay-shell`** owns window bounds events, click-through state commands, hotkey registration/dispatch, layout rectangle hit-test registry, `AppSettings`, `WidgetLayout`, and `ThemePack`.
- **`item-parser`** owns the clipboard capture service and canonical `ParsedItem`, `ItemMod`, `AffixSlotSummary`, and `ItemRarity` schemas shared by every downstream module.
- **`market-client`** owns league discovery, cached `CurrencyRate` / `UniqueRate` models, `TradeSearchRequest` / `TradeSearchResponse` models, SQLite cache tables, and rate-limiter state.
- **`price-check`** owns price-check filter generation, outlier trimming, and `PriceCheckResult`.
- **`currency-exchange`** owns conversion calculation, pinned ticker widget preferences, and bundled currency tooltip metadata.
- **`gear-compare`** owns `GearSlotSnapshot`, `StatWeightProfile`, and `GearDiffResult`.
- **`mod-explainer`** *(v0.2)* will own the JSON explainer pack schema and matching engine.
- **`plugin-runtime`** *(v0.2)* will own the plugin manifest schema, permission gate, and sandbox iframe/worker bridge.

## Build Order

1. **v0.1 Wave 1 (Foundations — parallelizable):** `overlay-shell`, `item-parser`
2. **v0.1 Wave 2 (Data & Standalone Tools — parallelizable):** `market-client`, `gear-compare`
3. **v0.1 Wave 3 (Market UI — parallelizable):** `price-check`, `currency-exchange`
4. **v0.2 Wave 4:** `mod-explainer`, `plugin-runtime`, plus optional PoB2/character import & optional GGG auth

Each module specification details live in [`SPEC.md`](./SPEC.md) until v0.2 modules warrant standalone `SPEC-<module-id>.md` files.
