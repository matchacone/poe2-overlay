import { invoke, type InvokeArgs } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type {
  HealthStatus,
  HitRect,
  HotkeyEventPayload,
  OverlayWindowState,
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
