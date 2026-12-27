# poe2-overlay

> An open-source, ToS-safe, local-first overlay companion for **Path of Exile 2** built with **Tauri v2** (Rust backend + React 19 / TypeScript / Tailwind CSS v4 frontend).

Designed for **new PoE 2 players** and **open-source customizers**, `poe2-overlay` floats transparently over PoE 2 in **Windowed Fullscreen** or **Windowed** mode, stays click-through during gameplay, and helps with price checking, currency exchange, and gear comparison without ever touching game memory or rendering APIs.

---

## ToS-Safety Pledge

`poe2-overlay` strictly follows Grinding Gear Games' Terms of Service:

- **No memory reading, no packet sniffing, no DLL/DirectX/Vulkan hooking or injection.**
- Supports **Windowed Fullscreen (Borderless)** and **Windowed** display modes via a standard transparent, always-on-top OS window.
- Item inspection uses standard OS clipboard copy (`Ctrl+Alt+C`, with `Ctrl+C` fallback) and restores your previous clipboard contents afterward.
- Market queries use public `poe.ninja` economy feeds and the official PoE 2 Trade API (`/api/trade2`) with strict dynamic `X-Rate-Limit-*` and `Retry-After` compliance.
- **100% local-first & zero telemetry.** No custom backend server, no analytics, no account required out of the box.

---

## Features (v0.1 MVP Complete)

- **Overlay Shell & Customization:** Transparent click-through canvas synced to PoE 2's client bounds (per-monitor DPI-aware), auto-hides on Alt-Tab, system tray menu (`Open Settings`, `Edit Layout`, `Toggle Demo Mode`, `Reset Click-Through`, `Quit`), drag-and-drop Edit Layout mode with discrete scale presets & opacity control, **PoE 2 Native Dark** and **Clean Minimal Dark** CSS-variable themes, live **Custom CSS Overrides**, and shareable JSON config bundle export/import.
- **PoE 2 Item Parser:** ToS-safe `Ctrl+Alt+C` / `Ctrl+C` capture with RAII clipboard save & restore, weapon DPS & defense calculation, mod tier & prefix/suffix extraction, open affix summary (`(advanced)` vs `(estimated)`), and 9 checked-in regression fixtures.
- **Currency Exchange Helper:** Live league selector prompt on first launch, bidirectional converter popup (`Ctrl+E`), 7-day inline SVG sparklines, plain-English "What does this currency do?" tooltips, offline stale-cache fallback, and optional pinned Currency Rate Ticker HUD widget.
- **Hybrid Price Checker:** Instant cached pricing for currencies & uniques, plus interactive rare item searches (`Ctrl+D`) with toggleable mod filters, IQR outlier trimming, price distribution histogram, top 10 listings, rate-limit countdown banner, and "Open on Trade Site" deep links.
- **Gear Compare:** Zero-setup clipboard equipped-slot snapshots (`weapon_main` through `ring_2`), side-by-side stat diffs, open prefix/suffix craftability breakdown, editable/importable JSON stat-weight profiles (`starter-balanced`), and live `Upgrade` / `Sidegrade` / `Downgrade` verdicts.
- **Demo / Sandbox Mode:** Test, price-check, compare, and theme the entire overlay with built-in PoE 2 item fixtures without having Path of Exile 2 installed or open.

### v0.2 Planned
- **Plain-English Mod & Crafting Explainer:** Community-editable JSON explainer packs.
- **Sandboxed Community Widget Plugin API:** Third-party JS/CSS widgets with declarative permissions.
- **Optional PoB2 / Character Import & GGG Auth.**
- **Linux AppImage** release alongside Windows installers.

---

## Default Global Hotkeys

| Action | Default Hotkey |
|---|---|
| Price Check (hover item in PoE 2) | `Ctrl+D` |
| Currency Exchange Converter | `Ctrl+E` |
| Gear Compare (hover item in PoE 2) | `Ctrl+Shift+D` |
| Edit Layout Mode | `Ctrl+Shift+L` |
| Dismiss Popup / Return Focus to PoE 2 | `Esc` |

All hotkeys can be customized inside **Settings → Global Hotkeys** (with automatic duplicate-binding validation).

---

## Installation (Windows 10/11)

Download either artifact from **GitHub Releases**:

1. **NSIS Installer (`poe2-overlay-*-setup.exe`)** — recommended per-user installation (no admin required).
2. **Portable Zip (`poe2-overlay-*-windows-x64-portable.zip`)** — extract anywhere and run `poe2-overlay.exe`.

### Windows SmartScreen Notice (Unsigned v0.1 Builds)
v0.1 releases ship **unsigned** while evaluating free open-source code signing (e.g., SignPath) before v1.0. Windows SmartScreen may display *"Windows protected your PC"*. Verify the download checksum first:

```powershell
Get-FileHash .\poe2-overlay-v0.1.0-windows-x64-portable.zip -Algorithm SHA256
# Compare output against SHA256SUMS.txt on the release page
```

If the SHA-256 matches, click **More info → Run anyway**.

---

## Troubleshooting

- **Overlay doesn't appear over PoE 2:** Set PoE 2's display mode to **Windowed Fullscreen** or **Windowed**. Exclusive Fullscreen is intentionally unsupported to stay ToS-safe.
- **Overlay feels stuck / stops passing clicks through:** Press **`Esc`**, or right-click the **system tray icon → Reset Click-Through**.
- **Item capture says "No Path of Exile 2 item under cursor":** Make sure your mouse is directly over an item tooltip inside PoE 2 (English client) when pressing `Ctrl+D` or `Ctrl+Shift+D`. Your previous clipboard text is always restored.
- **Offline / `Stale` badge showing:** Market feeds cache locally in SQLite (`cache.db`). When offline or if an upstream feed returns an error, cached rates remain visible marked `Stale`.
- **Custom CSS broke layout:** Open **Settings → Reset Custom CSS** to clear overrides instantly.

---

## Development & Building Locally

### Prerequisites
1. **Node.js** `22.x`+ and **npm** `10.x`+
2. **Rust toolchain** via [`rustup`](https://rustup.rs/) (`x86_64-pc-windows-msvc`)
3. **Visual Studio Build Tools** with *Desktop development with C++*
4. **Microsoft Edge WebView2 Runtime** (preinstalled on Windows 11)

### Commands
```powershell
npm install
npm run tauri dev          # Development mode (HMR + transparent overlay)

# Checks & tests
npm run typecheck
npm run lint
npm run test -- --run
npm run build
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml

# Production build (NSIS installer + standalone executable)
npm run tauri build
```

*(Note on Tauri updater signing: v0.1 ships unsigned releases via `.github/workflows/release.yml`. To enable signed auto-updates later, generate keys with `npm run tauri signer generate` and provision `TAURI_SIGNING_PRIVATE_KEY` in repository secrets.)*

---

## Documentation

- [`CAPABILITY-MAP.md`](./CAPABILITY-MAP.md) — Module boundaries, dependency direction, and build order
- [`SPEC.md`](./SPEC.md) — Technical specification, IPC contracts, data schemas, rate limiting, and testing strategy
- [`tasks/plan.md`](./tasks/plan.md) — Architecture decisions, phased roadmap, and risks
- [`tasks/todo.md`](./tasks/todo.md) — Vertical-sliced task breakdown and verification checkpoints

## License

Licensed under the [MIT License](./LICENSE).
