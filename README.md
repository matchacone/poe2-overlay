# poe2-overlay

> Working title — an open-source, ToS-safe, local-first overlay companion for **Path of Exile 2** built with **Tauri v2** (Rust backend + React/TypeScript/Tailwind CSS frontend).

Designed especially for **new PoE 2 players** and **open-source customizers**, `poe2-overlay` floats transparently over PoE 2 in **Windowed Fullscreen** or **Windowed** mode, stays click-through during gameplay, and helps with price checking, currency exchange, and gear comparison without ever touching game memory or rendering APIs.

---

## ToS-Safety Pledge

`poe2-overlay` strictly follows Grinding Gear Games' Terms of Service:

- **No memory reading, no packet sniffing, no DLL/DirectX/Vulkan hooking or injection.**
- Supports **Windowed Fullscreen (Borderless)** and **Windowed** display modes via a standard transparent, always-on-top OS window.
- Item inspection uses standard OS clipboard copy (`Ctrl+Alt+C`, with `Ctrl+C` fallback) and restores your previous clipboard contents afterward.
- Market queries use public community aggregators and the official PoE 2 Trade API with strict dynamic rate-limit header compliance.
- **100% local-first & zero telemetry.** No custom backend server, no analytics, no account required out of the box.

---

## Features

### v0.1 — Core Loop MVP
- **Overlay Shell & Customization:** Transparent click-through fullscreen canvas synced to PoE 2's window bounds, auto-hides on Alt-Tab, global hotkeys, drag-and-drop Edit Layout mode, **PoE 2 Native Dark** and **Clean Minimal Dark** CSS-variable themes, and JSON config/profile import-export.
- **PoE 2 Item Parser & Hybrid Price Checker:** Clipboard capture (`Ctrl+Alt+C`) with instant cached pricing for currencies/uniques via community aggregators (`poe2scout` / `poe.ninja`) plus on-demand filtered rare queries via the official PoE 2 Trade API (`/api/trade2`).
- **Currency Exchange Helper:** Live converter popup, optional pinned rate ticker HUD widget, 7-day trend sparklines, and new-player "What does this currency do?" tooltips.
- **Basic Gear Compare:** Zero-setup clipboard equipped-slot snapshots, side-by-side stat diffs, mod tier & open prefix/suffix craftability breakdown, and editable/importable JSON stat-weight profiles.
- **Demo / Sandbox Mode:** Run, test, and theme the entire overlay with realistic PoE 2 item fixtures without having Path of Exile 2 installed or open.

### v0.2 — Planned
- **Plain-English Mod & Crafting Explainer:** Community-editable JSON explainer packs for item mods, keywords, affix synergy, and keep/craft/vendor advice.
- **Sandboxed Community Widget Plugin API:** Load third-party JS/CSS widget bundles with declarative permissions.
- **Optional PoB2 / Character Import & GGG Auth:** Auto-populate equipped gear/stat weights and unlock higher personal Trade API rate limits.
- **Linux AppImage** release alongside Windows NSIS installer and portable `.zip`.

---

## Architecture

| Layer | Technology |
|---|---|
| Desktop Shell & Backend | **Tauri v2**, **Rust** (`tokio`, `reqwest`, `rusqlite`, `windows`, `arboard`, `serde`, `thiserror`, `tracing`) |
| Frontend UI | **React 19**, **TypeScript**, **Tailwind CSS v4**, **Vite**, **Zustand**, **Lucide Icons** |
| Persistence & Cache | Local SQLite TTL cache (market data) + JSON files (`settings.json`, `layout.json`, themes, stat-weight profiles) |
| Testing | `cargo test` (with real PoE 2 item fixtures & mocked HTTP) + `Vitest` & Testing Library |
| Distribution | MIT License, GitHub Releases (Windows NSIS installer + portable `.zip`), Tauri auto-updater |

---

## Prerequisites

Before scaffolding and building locally on **Windows 10/11**:

1. **Node.js** `22.x`+ and **npm** `10.x`+
2. **Rust toolchain** via [`rustup`](https://rustup.rs/) (`rustc` & `cargo` stable — MSVC target `x86_64-pc-windows-msvc`)
3. **Visual Studio Build Tools** with the *Desktop development with C++* workload
4. **Microsoft Edge WebView2 Runtime** (preinstalled on Windows 11 and most Windows 10 systems)

> **Current repository note:** This repository is initialized at the **specification & planning stage**. Rust (`rustc`/`cargo`) is not yet required until Task 1 scaffolding begins, and should be installed via `rustup` before running Tauri commands.

---

## Documentation

- [`CAPABILITY-MAP.md`](./CAPABILITY-MAP.md) — Module boundaries, dependency direction, and build order
- [`SPEC.md`](./SPEC.md) — Full technical specification, IPC contracts, data schemas, rate-limiting, theming, and testing strategy
- [`tasks/plan.md`](./tasks/plan.md) — Architecture decisions, dependency graph, phased roadmap, and risks
- [`tasks/todo.md`](./tasks/todo.md) — Vertical-sliced task breakdown and verification checkpoints

---

## Contributing & License

Open-source contributions are welcome once the initial specification is approved and v0.1 scaffolding lands. Licensed under the [MIT License](./LICENSE).
