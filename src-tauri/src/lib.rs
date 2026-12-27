pub mod currency_exchange;
pub mod error;
pub mod gear_compare;
pub mod item_parser;
pub mod market_client;
pub mod overlay_shell;
pub mod price_check;

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use currency_exchange::{
    convert_currency_with_rates, load_currency_tooltips, ConversionResult, CurrencyTooltip,
};
use error::{AppError, IpcError};
use gear_compare::diff::compare_items;
use gear_compare::profiles::{default_profile, parse_profile_json, upsert_profile, ProfileStore};
use gear_compare::snapshots::{clear_snapshot, pin_snapshot, SnapshotStore};
use gear_compare::{EquipmentSlot, GearDiffResult, GearSlotSnapshot, StatWeightProfile};
use item_parser::fixtures::{
    find_demo_fixture, list_demo_fixtures as load_demo_fixtures, DemoFixture,
};
use item_parser::{parse_item, ParsedItem};
use market_client::aggregator::{
    demo_fallback_currency_rates, offline_fallback_leagues, HttpMarketProvider,
};
use market_client::cache::MarketCache;
use market_client::trade2::{Trade2Client, TradeError};
use market_client::{CurrencyRate, LeagueInfo, MarketService};
use overlay_shell::bundle::{
    builtin_themes, export_bundle_json, parse_and_validate_bundle, parse_theme_json, upsert_theme,
    ConfigBundle, ThemePack, ThemeStore,
};
use overlay_shell::hit_test::{physical_to_logical, HitRect};
use overlay_shell::hotkeys::{self, HotkeyAction, HotkeyEventPayload, HOTKEY_TRIGGERED_EVENT};
use overlay_shell::storage::{
    validate_layouts, validate_settings, AppSettings, ConfigStore, WidgetLayout,
};
use overlay_shell::window_tracker::{
    compute_window_state, create_platform_tracker, OverlayWindowState, PhysicalRect,
};
use overlay_shell::{HealthStatus, OverlayRuntimeState};
use price_check::filters::{build_default_filters, build_trade_query_payload};
use price_check::instant::{demo_fallback_unique_rates, lookup_instant_price_from_rates};
use price_check::stats::summarize_listings;
use price_check::{PriceCheckResult, PriceFilterSelection};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, State, WebviewWindow};
use tauri_plugin_opener::OpenerExt;
use tracing_subscriber::EnvFilter;

pub const WINDOW_STATE_EVENT: &str = "overlay://window-state";
pub const RATE_LIMIT_EVENT: &str = "overlay://rate-limit";
pub const OPEN_SETTINGS_EVENT: &str = "overlay://open-settings";

#[tauri::command]
fn health_check() -> HealthStatus {
    overlay_shell::build_health_status()
}

#[tauri::command]
fn get_window_state(state: State<'_, OverlayRuntimeState>) -> OverlayWindowState {
    state
        .window_state
        .lock()
        .map(|guard| guard.clone())
        .unwrap_or_default()
}

#[tauri::command]
fn get_settings(state: State<'_, OverlayRuntimeState>) -> AppSettings {
    state
        .settings
        .lock()
        .map(|guard| guard.clone())
        .unwrap_or_default()
}

#[tauri::command]
fn update_settings(
    settings: AppSettings,
    app: AppHandle,
    state: State<'_, OverlayRuntimeState>,
) -> Result<AppSettings, IpcError> {
    let validated = validate_settings(&settings).map_err(IpcError::from)?;
    let persisted = if let Some(store) = state.config_store.lock().ok().and_then(|g| g.clone()) {
        store.save_settings(&validated).map_err(IpcError::from)?
    } else {
        validated
    };

    let hotkeys_changed = state
        .hotkeys
        .lock()
        .map(|g| *g != persisted.hotkeys)
        .unwrap_or(true);

    if let Ok(mut guard) = state.settings.lock() {
        *guard = persisted.clone();
    }
    if let Ok(mut guard) = state.hotkeys.lock() {
        *guard = persisted.hotkeys.clone();
    }

    let overlay_hwnd = state.overlay_hwnd.lock().ok().and_then(|g| *g);
    let game = state.tracker.find_game_window();
    let foreground = state.tracker.foreground_hwnd();
    let next_state =
        compute_window_state(game.as_ref(), foreground, overlay_hwnd, persisted.demo_mode);

    if let Ok(mut guard) = state.window_state.lock() {
        *guard = next_state.clone();
    }

    if let Some(window) = app.get_webview_window("overlay") {
        apply_window_visibility(&window, next_state.overlay_visible);
    }

    if hotkeys_changed {
        let was_registered = state.hotkeys_registered.lock().map(|g| *g).unwrap_or(false);
        if was_registered {
            hotkeys::unregister_all(&app);
            if let Ok(mut guard) = state.hotkeys_registered.lock() {
                *guard = false;
            }
        }
    }

    sync_hotkeys(&app, &state, next_state.overlay_visible);
    let _ = app.emit(WINDOW_STATE_EVENT, &next_state);
    Ok(persisted)
}

#[tauri::command]
fn get_layouts(state: State<'_, OverlayRuntimeState>) -> Vec<WidgetLayout> {
    state
        .layouts
        .lock()
        .map(|guard| guard.clone())
        .unwrap_or_else(|_| overlay_shell::storage::default_layouts())
}

#[tauri::command]
fn save_layouts(
    layouts: Vec<WidgetLayout>,
    state: State<'_, OverlayRuntimeState>,
) -> Result<Vec<WidgetLayout>, IpcError> {
    let validated = validate_layouts(&layouts).map_err(IpcError::from)?;
    let persisted = if let Some(store) = state.config_store.lock().ok().and_then(|g| g.clone()) {
        store.save_layouts(&validated).map_err(IpcError::from)?
    } else {
        validated
    };

    if let Ok(mut guard) = state.layouts.lock() {
        *guard = persisted.clone();
    }

    Ok(persisted)
}

#[tauri::command]
fn set_demo_mode(
    enabled: bool,
    app: AppHandle,
    state: State<'_, OverlayRuntimeState>,
) -> OverlayWindowState {
    if let Ok(mut settings_guard) = state.settings.lock() {
        settings_guard.demo_mode = enabled;
        if let Some(store) = state.config_store.lock().ok().and_then(|g| g.clone()) {
            let _ = store.save_settings(&settings_guard);
        }
    }

    let overlay_hwnd = state.overlay_hwnd.lock().ok().and_then(|g| *g);
    let game = state.tracker.find_game_window();
    let foreground = state.tracker.foreground_hwnd();
    let next_state = compute_window_state(game.as_ref(), foreground, overlay_hwnd, enabled);

    if let Ok(mut guard) = state.window_state.lock() {
        *guard = next_state.clone();
    }

    if let Some(window) = app.get_webview_window("overlay") {
        apply_window_visibility(&window, next_state.overlay_visible);
    }

    sync_hotkeys(&app, &state, next_state.overlay_visible);
    let _ = app.emit(WINDOW_STATE_EVENT, &next_state);
    next_state
}

#[tauri::command]
fn set_hit_rects(rects: Vec<HitRect>, app: AppHandle, state: State<'_, OverlayRuntimeState>) {
    let transition = {
        let cursor_local = app
            .get_webview_window("overlay")
            .and_then(|window| read_cursor_local(&window, &state));

        state.hit_test.lock().ok().and_then(|mut engine| {
            engine.set_rects(rects);
            engine.evaluate_transition(cursor_local)
        })
    };

    if let Some(ignore) = transition {
        if let Some(window) = app.get_webview_window("overlay") {
            let _ = window.set_ignore_cursor_events(ignore);
        }
    }
}

#[tauri::command]
fn set_overlay_interactive(
    interactive: bool,
    return_focus: Option<bool>,
    app: AppHandle,
    state: State<'_, OverlayRuntimeState>,
) {
    if let Ok(mut engine) = state.hit_test.lock() {
        engine.set_force_interactive(interactive);
        engine.reset_last_state(!interactive);
    }

    if let Some(window) = app.get_webview_window("overlay") {
        let _ = window.set_ignore_cursor_events(!interactive);
        if interactive {
            let _ = window.set_focus();
        }
    }

    if !interactive && return_focus.unwrap_or(false) {
        if let Some(game_hwnd) = state.last_game_hwnd.lock().ok().and_then(|g| *g) {
            let _ = state.tracker.focus_window(game_hwnd);
        }
    }
}

#[tauri::command]
fn parse_item_text(raw_text: String) -> Result<ParsedItem, IpcError> {
    parse_item(&raw_text).map_err(|err| IpcError::from(AppError::Parse(err.to_string())))
}

#[tauri::command]
fn list_demo_fixtures() -> Vec<DemoFixture> {
    load_demo_fixtures()
}

#[tauri::command]
fn inject_demo_fixture(
    fixture_id: String,
    action: HotkeyAction,
    app: AppHandle,
) -> Result<ParsedItem, IpcError> {
    let fixture = find_demo_fixture(&fixture_id).ok_or_else(|| {
        IpcError::from(AppError::Parse(format!(
            "unknown demo fixture '{fixture_id}'"
        )))
    })?;
    let parsed = parse_item(&fixture.raw_text)
        .map_err(|err| IpcError::from(AppError::Parse(err.to_string())))?;
    let _ = app.emit(
        HOTKEY_TRIGGERED_EVENT,
        HotkeyEventPayload {
            action,
            item: Some(parsed.clone()),
            error: None,
        },
    );
    Ok(parsed)
}

#[tauri::command]
async fn get_leagues(
    force_refresh: Option<bool>,
    state: State<'_, OverlayRuntimeState>,
) -> Result<Vec<LeagueInfo>, IpcError> {
    let Some(market) = state.market.get().cloned() else {
        return Ok(offline_fallback_leagues());
    };
    Ok(market.get_leagues(force_refresh.unwrap_or(false)).await)
}

#[tauri::command]
async fn get_currency_rates(
    league: String,
    force_refresh: Option<bool>,
    state: State<'_, OverlayRuntimeState>,
) -> Result<Vec<CurrencyRate>, IpcError> {
    let (ttl_secs, demo_mode) = state
        .settings
        .lock()
        .map(|s| (s.cache_ttl_seconds.currency, s.demo_mode))
        .unwrap_or((300, true));

    let Some(market) = state.market.get().cloned() else {
        return if demo_mode {
            Ok(demo_fallback_currency_rates())
        } else {
            Err(IpcError::from(AppError::Cache(
                "market service not initialized".to_string(),
            )))
        };
    };

    match market
        .get_currency_rates(&league, ttl_secs, force_refresh.unwrap_or(false))
        .await
    {
        Ok(rates) if !rates.is_empty() => Ok(rates),
        Ok(_) if demo_mode => Ok(demo_fallback_currency_rates()),
        Ok(rates) => Ok(rates),
        Err(err) => {
            if demo_mode {
                Ok(demo_fallback_currency_rates())
            } else {
                Err(IpcError::from(AppError::Network(err.to_string())))
            }
        }
    }
}

#[tauri::command]
async fn convert_currency(
    league: String,
    from: String,
    to: String,
    amount: f64,
    state: State<'_, OverlayRuntimeState>,
) -> Result<ConversionResult, IpcError> {
    let rates = get_currency_rates(league, Some(false), state).await?;
    convert_currency_with_rates(&rates, &from, &to, amount).map_err(IpcError::from)
}

#[tauri::command]
fn get_currency_tooltips() -> HashMap<String, CurrencyTooltip> {
    load_currency_tooltips()
}

#[tauri::command]
async fn lookup_instant_price(
    league: String,
    item: ParsedItem,
    state: State<'_, OverlayRuntimeState>,
) -> Result<Option<PriceCheckResult>, IpcError> {
    let (currency_ttl, unique_ttl, demo_mode) = state
        .settings
        .lock()
        .map(|s| {
            (
                s.cache_ttl_seconds.currency,
                s.cache_ttl_seconds.uniques,
                s.demo_mode,
            )
        })
        .unwrap_or((300, 600, true));

    let market = state.market.get().cloned();
    let currency_rates = match market {
        Some(ref m) => m
            .get_currency_rates(&league, currency_ttl, false)
            .await
            .unwrap_or_else(|_| {
                if demo_mode {
                    demo_fallback_currency_rates()
                } else {
                    Vec::new()
                }
            }),
        None if demo_mode => demo_fallback_currency_rates(),
        None => Vec::new(),
    };

    let unique_rates = match market {
        Some(ref m) => m
            .get_unique_rates(&league, unique_ttl, false)
            .await
            .unwrap_or_else(|_| {
                if demo_mode {
                    demo_fallback_unique_rates()
                } else {
                    Vec::new()
                }
            }),
        None if demo_mode => demo_fallback_unique_rates(),
        None => Vec::new(),
    };

    let unique_rates = if unique_rates.is_empty() && demo_mode {
        demo_fallback_unique_rates()
    } else {
        unique_rates
    };

    Ok(lookup_instant_price_from_rates(
        &league,
        &item,
        &currency_rates,
        &unique_rates,
    ))
}

#[tauri::command]
async fn build_price_filters(
    item: ParsedItem,
    state: State<'_, OverlayRuntimeState>,
) -> Result<Vec<PriceFilterSelection>, IpcError> {
    let stat_map = match state.trade2.get().cloned() {
        Some(client) => client.get_stat_map().await,
        None => HashMap::new(),
    };
    Ok(build_default_filters(&item, &stat_map))
}

#[tauri::command]
async fn search_trade_item(
    league: String,
    item: ParsedItem,
    filters: Vec<PriceFilterSelection>,
    app: AppHandle,
    state: State<'_, OverlayRuntimeState>,
) -> Result<PriceCheckResult, IpcError> {
    let Some(trade2) = state.trade2.get().cloned() else {
        return Err(IpcError::from(AppError::Internal(
            "trade2 client not initialized".to_string(),
        )));
    };

    let query_payload = build_trade_query_payload(&item, &filters);
    let output = match trade2.search_and_fetch(&league, &query_payload).await {
        Ok(out) => out,
        Err(TradeError::RateLimited(evt)) => {
            let _ = app.emit(RATE_LIMIT_EVENT, &evt);
            return Err(IpcError::from(AppError::RateLimited {
                bucket: evt.bucket,
                retry_after_ms: evt.retry_after_ms,
                remaining: evt.remaining,
            }));
        }
        Err(err) => {
            return Err(IpcError::from(AppError::Network(err.to_string())));
        }
    };

    let (currency_ttl, demo_mode) = state
        .settings
        .lock()
        .map(|s| (s.cache_ttl_seconds.currency, s.demo_mode))
        .unwrap_or((300, true));

    let rates = match state.market.get().cloned() {
        Some(m) => m
            .get_currency_rates(&league, currency_ttl, false)
            .await
            .unwrap_or_else(|_| {
                if demo_mode {
                    demo_fallback_currency_rates()
                } else {
                    Vec::new()
                }
            }),
        None if demo_mode => demo_fallback_currency_rates(),
        None => Vec::new(),
    };

    let (listings, median_price, min_price, p25_exalted, p75_exalted, histogram) =
        summarize_listings(output.listings, &rates);

    let fetched_at = market_client::aggregator::format_unix_iso8601(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0),
    );

    Ok(PriceCheckResult {
        source: "trade2-live".to_string(),
        league: Some(league),
        query_id: Some(output.query_id),
        trade_url: Some(output.trade_url),
        total_listings: output.total_listings,
        median_price,
        min_price,
        p25_exalted,
        p75_exalted,
        listings,
        histogram,
        sparkline_7d: Vec::new(),
        change_7d_pct: None,
        liquidity: None,
        fetched_at,
        is_stale: false,
        rate_limit_note: output.rate_limit_note,
    })
}

#[tauri::command]
fn open_external_url(url: String, app: AppHandle) -> Result<(), IpcError> {
    if !url.starts_with("https://www.pathofexile.com/trade2/") {
        return Err(IpcError::from(AppError::Config(
            "only official Path of Exile 2 trade URLs may be opened".to_string(),
        )));
    }
    app.opener()
        .open_url(&url, None::<&str>)
        .map_err(|err| IpcError::from(AppError::Internal(err.to_string())))
}

#[tauri::command]
fn get_slot_snapshots(state: State<'_, OverlayRuntimeState>) -> Vec<GearSlotSnapshot> {
    state
        .gear_snapshots
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default()
}

#[tauri::command]
fn pin_slot_snapshot(
    slot: EquipmentSlot,
    item: ParsedItem,
    state: State<'_, OverlayRuntimeState>,
) -> Result<Vec<GearSlotSnapshot>, IpcError> {
    let updated = {
        let mut guard = state.gear_snapshots.lock().map_err(|_| {
            IpcError::from(AppError::Internal("snapshot lock poisoned".to_string()))
        })?;
        pin_snapshot(&mut guard, slot, item);
        guard.clone()
    };
    if let Some(store) = state.snapshot_store.get() {
        store.save(&updated).map_err(IpcError::from)?;
    }
    Ok(updated)
}

#[tauri::command]
fn clear_slot_snapshot(
    slot: EquipmentSlot,
    state: State<'_, OverlayRuntimeState>,
) -> Result<Vec<GearSlotSnapshot>, IpcError> {
    let updated = {
        let mut guard = state.gear_snapshots.lock().map_err(|_| {
            IpcError::from(AppError::Internal("snapshot lock poisoned".to_string()))
        })?;
        clear_snapshot(&mut guard, slot);
        guard.clone()
    };
    if let Some(store) = state.snapshot_store.get() {
        store.save(&updated).map_err(IpcError::from)?;
    }
    Ok(updated)
}

#[tauri::command]
fn compare_item_to_slot(
    slot: EquipmentSlot,
    candidate: ParsedItem,
    profile_id: String,
    state: State<'_, OverlayRuntimeState>,
) -> GearDiffResult {
    let equipped = state
        .gear_snapshots
        .lock()
        .ok()
        .and_then(|list| list.iter().find(|s| s.slot == slot).map(|s| s.item.clone()));

    let profile = state
        .stat_profiles
        .lock()
        .ok()
        .and_then(|list| list.iter().find(|p| p.id == profile_id).cloned())
        .unwrap_or_else(default_profile);

    compare_items(slot, equipped.as_ref(), &candidate, &profile)
}

#[tauri::command]
fn list_stat_profiles(state: State<'_, OverlayRuntimeState>) -> Vec<StatWeightProfile> {
    state
        .stat_profiles
        .lock()
        .map(|g| g.clone())
        .unwrap_or_else(|_| vec![default_profile()])
}

#[tauri::command]
fn save_stat_profile(
    profile: StatWeightProfile,
    state: State<'_, OverlayRuntimeState>,
) -> Result<Vec<StatWeightProfile>, IpcError> {
    let updated = {
        let mut guard = state
            .stat_profiles
            .lock()
            .map_err(|_| IpcError::from(AppError::Internal("profile lock poisoned".to_string())))?;
        upsert_profile(&mut guard, profile).map_err(IpcError::from)?;
        guard.clone()
    };
    if let Some(store) = state.profile_store.get() {
        store.save(&updated).map_err(IpcError::from)?;
    }
    Ok(updated)
}

#[tauri::command]
fn import_stat_profile(
    raw_json: String,
    state: State<'_, OverlayRuntimeState>,
) -> Result<Vec<StatWeightProfile>, IpcError> {
    let parsed = parse_profile_json(&raw_json).map_err(IpcError::from)?;
    save_stat_profile(parsed, state)
}

#[tauri::command]
fn list_themes(state: State<'_, OverlayRuntimeState>) -> Vec<ThemePack> {
    let mut all = builtin_themes();
    if let Ok(custom) = state.custom_themes.lock() {
        all.extend(custom.iter().cloned());
    }
    all
}

#[tauri::command]
fn import_theme_json(
    raw_json: String,
    state: State<'_, OverlayRuntimeState>,
) -> Result<ThemePack, IpcError> {
    let parsed = parse_theme_json(&raw_json).map_err(IpcError::from)?;
    let (saved_theme, updated_list) = {
        let mut guard = state
            .custom_themes
            .lock()
            .map_err(|_| IpcError::from(AppError::Internal("theme lock poisoned".to_string())))?;
        let theme = upsert_theme(&mut guard, parsed).map_err(IpcError::from)?;
        (theme, guard.clone())
    };
    if let Some(store) = state.theme_store.get() {
        store.save(&updated_list).map_err(IpcError::from)?;
    }
    Ok(saved_theme)
}

#[tauri::command]
fn export_config_bundle(state: State<'_, OverlayRuntimeState>) -> Result<String, IpcError> {
    let settings = state.settings.lock().map(|g| g.clone()).unwrap_or_default();
    let layouts = state
        .layouts
        .lock()
        .map(|g| g.clone())
        .unwrap_or_else(|_| overlay_shell::storage::default_layouts());
    let profiles = state
        .stat_profiles
        .lock()
        .map(|g| g.clone())
        .unwrap_or_else(|_| vec![default_profile()]);
    let themes = state
        .custom_themes
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default();

    export_bundle_json(settings, layouts, profiles, themes).map_err(IpcError::from)
}

#[tauri::command]
fn import_config_bundle(
    raw_json: String,
    app: AppHandle,
    state: State<'_, OverlayRuntimeState>,
) -> Result<ConfigBundle, IpcError> {
    let bundle = parse_and_validate_bundle(&raw_json).map_err(IpcError::from)?;

    if let Some(store) = state.config_store.lock().ok().and_then(|g| g.clone()) {
        store
            .save_settings(&bundle.settings)
            .map_err(IpcError::from)?;
        store
            .save_layouts(&bundle.layouts)
            .map_err(IpcError::from)?;
    }
    if let Some(store) = state.profile_store.get() {
        if !bundle.stat_profiles.is_empty() {
            store.save(&bundle.stat_profiles).map_err(IpcError::from)?;
        }
    }
    if let Some(store) = state.theme_store.get() {
        store.save(&bundle.custom_themes).map_err(IpcError::from)?;
    }

    if let Ok(mut g) = state.settings.lock() {
        *g = bundle.settings.clone();
    }
    if let Ok(mut g) = state.layouts.lock() {
        *g = bundle.layouts.clone();
    }
    if let Ok(mut g) = state.hotkeys.lock() {
        *g = bundle.settings.hotkeys.clone();
    }
    if !bundle.stat_profiles.is_empty() {
        if let Ok(mut g) = state.stat_profiles.lock() {
            *g = bundle.stat_profiles.clone();
        }
    }
    if let Ok(mut g) = state.custom_themes.lock() {
        *g = bundle.custom_themes.clone();
    }

    let overlay_hwnd = state.overlay_hwnd.lock().ok().and_then(|g| *g);
    let game = state.tracker.find_game_window();
    let foreground = state.tracker.foreground_hwnd();
    let next_state = compute_window_state(
        game.as_ref(),
        foreground,
        overlay_hwnd,
        bundle.settings.demo_mode,
    );
    if let Ok(mut g) = state.window_state.lock() {
        *g = next_state.clone();
    }
    if let Some(window) = app.get_webview_window("overlay") {
        apply_window_visibility(&window, next_state.overlay_visible);
    }

    hotkeys::unregister_all(&app);
    if let Ok(mut g) = state.hotkeys_registered.lock() {
        *g = false;
    }
    sync_hotkeys(&app, &state, next_state.overlay_visible);
    let _ = app.emit(WINDOW_STATE_EVENT, &next_state);
    Ok(bundle)
}

fn read_cursor_local(window: &WebviewWindow, state: &OverlayRuntimeState) -> Option<(f64, f64)> {
    let cursor = state.tracker.cursor_position()?;
    let origin = window.outer_position().ok()?;
    let scale = window.scale_factor().unwrap_or(1.0);
    Some(physical_to_logical(cursor, (origin.x, origin.y), scale))
}

fn apply_window_bounds(window: &WebviewWindow, bounds: &PhysicalRect) {
    let _ = window.set_position(PhysicalPosition::new(bounds.x, bounds.y));
    let _ = window.set_size(PhysicalSize::new(bounds.width, bounds.height));
}

fn apply_window_visibility(window: &WebviewWindow, visible: bool) {
    if visible {
        let _ = window.show();
    } else {
        let _ = window.hide();
    }
}

fn sync_hotkeys(app: &AppHandle, state: &OverlayRuntimeState, should_register: bool) {
    let already_registered = state.hotkeys_registered.lock().map(|g| *g).unwrap_or(false);

    if should_register && !already_registered {
        let bindings = state.hotkeys.lock().map(|g| g.clone()).unwrap_or_default();
        if let Err(err) = hotkeys::register_bindings(app, &bindings) {
            tracing::warn!("hotkey registration warning: {err}");
        } else if let Ok(mut guard) = state.hotkeys_registered.lock() {
            *guard = true;
        }
    } else if !should_register && already_registered {
        hotkeys::unregister_all(app);
        if let Ok(mut guard) = state.hotkeys_registered.lock() {
            *guard = false;
        }
    }
}

fn spawn_window_monitor(app: AppHandle, window: WebviewWindow) {
    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_millis(250));
        let mut last_bounds: Option<PhysicalRect> = None;
        let mut last_visible: Option<bool> = None;
        let mut last_state: Option<OverlayWindowState> = None;

        loop {
            interval.tick().await;

            let runtime = app.state::<OverlayRuntimeState>();
            let demo_mode = runtime
                .window_state
                .lock()
                .map(|g| g.demo_mode)
                .unwrap_or(true);
            let overlay_hwnd = runtime.overlay_hwnd.lock().ok().and_then(|g| *g);

            let game = runtime.tracker.find_game_window();
            let foreground = runtime.tracker.foreground_hwnd();

            if let Some(snapshot) = &game {
                if let Ok(mut hwnd_guard) = runtime.last_game_hwnd.lock() {
                    *hwnd_guard = Some(snapshot.hwnd);
                }
            }

            let next_state =
                compute_window_state(game.as_ref(), foreground, overlay_hwnd, demo_mode);

            if next_state.game_found {
                if let Some(bounds) = &next_state.bounds {
                    if last_bounds.as_ref() != Some(bounds) {
                        apply_window_bounds(&window, bounds);
                        last_bounds = Some(bounds.clone());
                    }
                }
            } else {
                last_bounds = None;
            }

            if last_visible != Some(next_state.overlay_visible) {
                apply_window_visibility(&window, next_state.overlay_visible);
                last_visible = Some(next_state.overlay_visible);
            }

            sync_hotkeys(&app, &runtime, next_state.overlay_visible);

            if last_state.as_ref() != Some(&next_state) {
                if let Ok(mut guard) = runtime.window_state.lock() {
                    *guard = next_state.clone();
                }
                let _ = app.emit(WINDOW_STATE_EVENT, &next_state);
                last_state = Some(next_state);
            }
        }
    });
}

fn spawn_hit_test_loop(app: AppHandle, window: WebviewWindow) {
    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_millis(40));

        loop {
            interval.tick().await;

            let runtime = app.state::<OverlayRuntimeState>();
            let visible = runtime
                .window_state
                .lock()
                .map(|g| g.overlay_visible)
                .unwrap_or(false);

            if !visible {
                continue;
            }

            let cursor_local = read_cursor_local(&window, &runtime);
            let transition = runtime
                .hit_test
                .lock()
                .ok()
                .and_then(|mut engine| engine.evaluate_transition(cursor_local));

            if let Some(ignore) = transition {
                let _ = window.set_ignore_cursor_events(ignore);
            }
        }
    });
}

fn build_tray_menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let open_settings =
        MenuItem::with_id(app, "open_settings", "Open Settings", true, None::<&str>)?;
    let edit_layout = MenuItem::with_id(app, "edit_layout", "Edit Layout", true, None::<&str>)?;
    let toggle_demo =
        MenuItem::with_id(app, "toggle_demo", "Toggle Demo Mode", true, None::<&str>)?;
    let reset_click = MenuItem::with_id(
        app,
        "reset_click_through",
        "Reset Click-Through",
        true,
        None::<&str>,
    )?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;

    Menu::with_items(
        app,
        &[
            &open_settings,
            &edit_layout,
            &toggle_demo,
            &reset_click,
            &quit,
        ],
    )
}

fn handle_tray_menu_event(app: &AppHandle, id: &str) {
    match id {
        "open_settings" => {
            if let Some(window) = app.get_webview_window("overlay") {
                let _ = window.show();
                let _ = window.set_ignore_cursor_events(false);
                let _ = window.set_focus();
            }
            let _ = app.emit(OPEN_SETTINGS_EVENT, ());
        }
        "edit_layout" => {
            if let Some(window) = app.get_webview_window("overlay") {
                let _ = window.show();
                let _ = window.set_ignore_cursor_events(false);
            }
            let _ = app.emit(
                HOTKEY_TRIGGERED_EVENT,
                HotkeyEventPayload {
                    action: HotkeyAction::EditLayout,
                    item: None,
                    error: None,
                },
            );
        }
        "toggle_demo" => {
            let runtime = app.state::<OverlayRuntimeState>();
            let next = runtime
                .settings
                .lock()
                .map(|s| !s.demo_mode)
                .unwrap_or(true);
            let _ = set_demo_mode(next, app.clone(), runtime);
        }
        "reset_click_through" => {
            let runtime = app.state::<OverlayRuntimeState>();
            set_overlay_interactive(false, Some(true), app.clone(), runtime);
        }
        "quit" => {
            app.exit(0);
        }
        _ => {}
    }
}

pub fn run() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt().with_env_filter(filter).try_init();

    let tracker: Arc<dyn overlay_shell::window_tracker::WindowTracker> =
        Arc::from(create_platform_tracker());
    let runtime_state = OverlayRuntimeState::new(tracker);

    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .manage(runtime_state)
        .setup(|app| {
            let config_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| std::path::PathBuf::from("."));
            let cache_path = config_dir.join("cache.db");
            let market_cache = match MarketCache::open(&cache_path) {
                Ok(cache) => Arc::new(cache),
                Err(err) => {
                    tracing::warn!("failed to open disk cache ({err}); using in-memory cache");
                    Arc::new(
                        MarketCache::open_in_memory()
                            .expect("in-memory sqlite cache must initialize"),
                    )
                }
            };
            let market_service = Arc::new(MarketService::new(
                market_cache.clone(),
                Arc::new(HttpMarketProvider::new()),
            ));
            let trade2_client = Arc::new(Trade2Client::new(market_cache));
            let snapshot_store = SnapshotStore::new(config_dir.clone());
            let loaded_snapshots = snapshot_store.load();
            let profile_store = ProfileStore::new(config_dir.clone());
            let loaded_profiles = profile_store.load();
            let theme_store = ThemeStore::new(config_dir.clone());
            let loaded_themes = theme_store.load();
            let store = ConfigStore::new(config_dir);
            let loaded_settings = store.load_settings();
            let loaded_layouts = store.load_layouts();

            {
                let runtime = app.state::<OverlayRuntimeState>();
                if let Ok(mut guard) = runtime.config_store.lock() {
                    *guard = Some(store);
                }
                if let Ok(mut guard) = runtime.settings.lock() {
                    *guard = loaded_settings.clone();
                }
                if let Ok(mut guard) = runtime.layouts.lock() {
                    *guard = loaded_layouts;
                }
                if let Ok(mut guard) = runtime.hotkeys.lock() {
                    *guard = loaded_settings.hotkeys.clone();
                }
                if let Ok(mut guard) = runtime.window_state.lock() {
                    guard.demo_mode = loaded_settings.demo_mode;
                };
                let _ = runtime.market.set(market_service);
                let _ = runtime.trade2.set(trade2_client);
                if let Ok(mut guard) = runtime.gear_snapshots.lock() {
                    *guard = loaded_snapshots;
                }
                let _ = runtime.snapshot_store.set(snapshot_store);
                if let Ok(mut guard) = runtime.stat_profiles.lock() {
                    *guard = loaded_profiles;
                }
                let _ = runtime.profile_store.set(profile_store);
                if let Ok(mut guard) = runtime.custom_themes.lock() {
                    *guard = loaded_themes;
                }
                let _ = runtime.theme_store.set(theme_store);
            }

            if let Ok(menu) = build_tray_menu(app.handle()) {
                let mut builder = TrayIconBuilder::new()
                    .tooltip("poe2-overlay")
                    .menu(&menu)
                    .on_menu_event(|app_handle, event| {
                        handle_tray_menu_event(app_handle, event.id().as_ref());
                    });
                if let Some(icon) = app.default_window_icon() {
                    builder = builder.icon(icon.clone());
                }
                if let Err(err) = builder.build(app) {
                    tracing::warn!("failed to create system tray icon: {err}");
                }
            }

            if let Some(window) = app.get_webview_window("overlay") {
                let _ = window.set_ignore_cursor_events(true);
                if let Ok(mut engine) = app.state::<OverlayRuntimeState>().hit_test.lock() {
                    engine.reset_last_state(true);
                }

                #[cfg(windows)]
                {
                    if let Ok(raw_hwnd) = window.hwnd() {
                        let hwnd_val = raw_hwnd.0 as isize;
                        overlay_shell::win32::apply_overlay_window_styles(hwnd_val);
                        if let Ok(mut guard) =
                            app.state::<OverlayRuntimeState>().overlay_hwnd.lock()
                        {
                            *guard = Some(hwnd_val);
                        }
                    }
                }

                let runtime = app.state::<OverlayRuntimeState>();
                sync_hotkeys(app.handle(), &runtime, loaded_settings.demo_mode);

                spawn_window_monitor(app.handle().clone(), window.clone());
                spawn_hit_test_loop(app.handle().clone(), window);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            health_check,
            get_window_state,
            get_settings,
            update_settings,
            get_layouts,
            save_layouts,
            set_demo_mode,
            set_hit_rects,
            set_overlay_interactive,
            parse_item_text,
            list_demo_fixtures,
            inject_demo_fixture,
            get_leagues,
            get_currency_rates,
            convert_currency,
            get_currency_tooltips,
            lookup_instant_price,
            build_price_filters,
            search_trade_item,
            open_external_url,
            get_slot_snapshots,
            pin_slot_snapshot,
            clear_slot_snapshot,
            compare_item_to_slot,
            list_stat_profiles,
            save_stat_profile,
            import_stat_profile,
            list_themes,
            import_theme_json,
            export_config_bundle,
            import_config_bundle
        ])
        .run(tauri::generate_context!())
        .expect("error while running poe2-overlay");
}
