import { invoke, type InvokeArgs } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type {
  AppSettings,
  ConfigBundle,
  ConversionResult,
  CurrencyRate,
  CurrencyTooltip,
  DemoFixture,
  EquipmentSlot,
  GearDiffResult,
  GearSlotSnapshot,
  HealthStatus,
  HitRect,
  HotkeyAction,
  HotkeyEventPayload,
  LeagueInfo,
  OverlayWindowState,
  ParsedItem,
  PriceCheckResult,
  PriceFilterSelection,
  RateLimitEvent,
  StatWeightProfile,
  ThemePack,
  ToastPayload,
  WidgetLayout,
} from '@/types/contracts';

export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

export async function invokeCommand<T>(command: string, args?: InvokeArgs): Promise<T> {
  return invoke<T>(command, args);
}

export async function healthCheck(): Promise<HealthStatus> {
  return invokeCommand<HealthStatus>('health_check');
}

export async function getWindowState(): Promise<OverlayWindowState> {
  return invokeCommand<OverlayWindowState>('get_window_state');
}

export async function getSettings(): Promise<AppSettings | null> {
  if (!isTauriRuntime()) {
    return null;
  }
  return invokeCommand<AppSettings>('get_settings');
}

export async function updateSettings(settings: AppSettings): Promise<AppSettings | null> {
  if (!isTauriRuntime()) {
    return null;
  }
  return invokeCommand<AppSettings>('update_settings', { settings });
}

export async function getLayouts(): Promise<WidgetLayout[] | null> {
  if (!isTauriRuntime()) {
    return null;
  }
  return invokeCommand<WidgetLayout[]>('get_layouts');
}

export async function saveLayouts(layouts: WidgetLayout[]): Promise<WidgetLayout[] | null> {
  if (!isTauriRuntime()) {
    return null;
  }
  return invokeCommand<WidgetLayout[]>('save_layouts', { layouts });
}

export async function setDemoMode(enabled: boolean): Promise<OverlayWindowState | null> {
  if (!isTauriRuntime()) {
    return null;
  }
  return invokeCommand<OverlayWindowState>('set_demo_mode', { enabled });
}

export async function setHitRects(rects: HitRect[]): Promise<void> {
  if (!isTauriRuntime()) {
    return;
  }
  await invokeCommand<void>('set_hit_rects', { rects });
}

export async function setOverlayInteractive(
  interactive: boolean,
  returnFocus = false,
): Promise<void> {
  if (!isTauriRuntime()) {
    return;
  }
  await invokeCommand<void>('set_overlay_interactive', { interactive, returnFocus });
}

export async function onWindowState(
  handler: (state: OverlayWindowState) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    return () => {};
  }
  return listen<OverlayWindowState>('overlay://window-state', (event) => {
    handler(event.payload);
  });
}

export async function onHotkeyTriggered(
  handler: (payload: HotkeyEventPayload) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    return () => {};
  }
  return listen<HotkeyEventPayload>('overlay://hotkey-triggered', (event) => {
    handler(event.payload);
  });
}

export async function parseItemText(rawText: string): Promise<ParsedItem> {
  return invokeCommand<ParsedItem>('parse_item_text', { rawText });
}

export async function listDemoFixtures(): Promise<DemoFixture[]> {
  if (!isTauriRuntime()) {
    return [];
  }
  return invokeCommand<DemoFixture[]>('list_demo_fixtures');
}

export async function injectDemoFixture(
  fixtureId: string,
  action: HotkeyAction,
): Promise<ParsedItem | null> {
  if (!isTauriRuntime()) {
    return null;
  }
  return invokeCommand<ParsedItem>('inject_demo_fixture', { fixtureId, action });
}

export async function onToast(handler: (payload: ToastPayload) => void): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    return () => {};
  }
  return listen<ToastPayload>('overlay://toast', (event) => {
    handler(event.payload);
  });
}

export async function getLeagues(forceRefresh = false): Promise<LeagueInfo[]> {
  if (!isTauriRuntime()) {
    return [
      { id: 'Standard', text: 'Standard', realm: 'poe2', isStale: true },
      { id: 'Hardcore', text: 'Hardcore', realm: 'poe2', isStale: true },
    ];
  }
  return invokeCommand<LeagueInfo[]>('get_leagues', { forceRefresh });
}

export async function getCurrencyRates(
  league: string,
  forceRefresh = false,
): Promise<CurrencyRate[]> {
  if (!isTauriRuntime()) {
    return [];
  }
  return invokeCommand<CurrencyRate[]>('get_currency_rates', { league, forceRefresh });
}

export async function convertCurrency(
  league: string,
  from: string,
  to: string,
  amount: number,
): Promise<ConversionResult | null> {
  if (!isTauriRuntime()) {
    return null;
  }
  return invokeCommand<ConversionResult>('convert_currency', { league, from, to, amount });
}

export async function getCurrencyTooltips(): Promise<Record<string, CurrencyTooltip>> {
  if (!isTauriRuntime()) {
    return {};
  }
  return invokeCommand<Record<string, CurrencyTooltip>>('get_currency_tooltips');
}

export async function lookupInstantPrice(
  league: string,
  item: ParsedItem,
): Promise<PriceCheckResult | null> {
  if (!isTauriRuntime()) {
    return null;
  }
  return invokeCommand<PriceCheckResult | null>('lookup_instant_price', { league, item });
}

export async function buildPriceFilters(item: ParsedItem): Promise<PriceFilterSelection[]> {
  if (!isTauriRuntime()) {
    return [];
  }
  return invokeCommand<PriceFilterSelection[]>('build_price_filters', { item });
}

export async function searchTradeItem(
  league: string,
  item: ParsedItem,
  filters: PriceFilterSelection[],
): Promise<PriceCheckResult> {
  return invokeCommand<PriceCheckResult>('search_trade_item', { league, item, filters });
}

export async function openExternalUrl(url: string): Promise<void> {
  if (!isTauriRuntime()) {
    window.open(url, '_blank', 'noopener,noreferrer');
    return;
  }
  await invokeCommand<void>('open_external_url', { url });
}

export async function onRateLimit(
  handler: (payload: RateLimitEvent) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    return () => {};
  }
  return listen<RateLimitEvent>('overlay://rate-limit', (event) => {
    handler(event.payload);
  });
}

export async function getSlotSnapshots(): Promise<GearSlotSnapshot[]> {
  if (!isTauriRuntime()) {
    return [];
  }
  return invokeCommand<GearSlotSnapshot[]>('get_slot_snapshots');
}

export async function pinSlotSnapshot(
  slot: EquipmentSlot,
  item: ParsedItem,
): Promise<GearSlotSnapshot[]> {
  if (!isTauriRuntime()) {
    return [];
  }
  return invokeCommand<GearSlotSnapshot[]>('pin_slot_snapshot', { slot, item });
}

export async function clearSlotSnapshot(slot: EquipmentSlot): Promise<GearSlotSnapshot[]> {
  if (!isTauriRuntime()) {
    return [];
  }
  return invokeCommand<GearSlotSnapshot[]>('clear_slot_snapshot', { slot });
}

export async function compareItemToSlot(
  slot: EquipmentSlot,
  candidate: ParsedItem,
  profileId: string,
): Promise<GearDiffResult | null> {
  if (!isTauriRuntime()) {
    return null;
  }
  return invokeCommand<GearDiffResult>('compare_item_to_slot', {
    slot,
    candidate,
    profileId,
  });
}

export async function listStatProfiles(): Promise<StatWeightProfile[]> {
  if (!isTauriRuntime()) {
    return [];
  }
  return invokeCommand<StatWeightProfile[]>('list_stat_profiles');
}

export async function saveStatProfile(profile: StatWeightProfile): Promise<StatWeightProfile[]> {
  if (!isTauriRuntime()) {
    return [];
  }
  return invokeCommand<StatWeightProfile[]>('save_stat_profile', { profile });
}

export async function importStatProfile(rawJson: string): Promise<StatWeightProfile[]> {
  return invokeCommand<StatWeightProfile[]>('import_stat_profile', { rawJson });
}

export async function listThemes(): Promise<ThemePack[]> {
  if (!isTauriRuntime()) {
    return [];
  }
  return invokeCommand<ThemePack[]>('list_themes');
}

export async function importThemeJson(rawJson: string): Promise<ThemePack> {
  return invokeCommand<ThemePack>('import_theme_json', { rawJson });
}

export async function exportConfigBundle(): Promise<string> {
  return invokeCommand<string>('export_config_bundle');
}

export async function importConfigBundle(rawJson: string): Promise<ConfigBundle> {
  return invokeCommand<ConfigBundle>('import_config_bundle', { rawJson });
}

export async function onOpenSettings(handler: () => void): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    return () => {};
  }
  return listen<void>('overlay://open-settings', () => {
    handler();
  });
}
