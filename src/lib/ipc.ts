import { invoke, type InvokeArgs } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type {
  AppSettings,
  DemoFixture,
  HealthStatus,
  HitRect,
  HotkeyAction,
  HotkeyEventPayload,
  OverlayWindowState,
  ParsedItem,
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
