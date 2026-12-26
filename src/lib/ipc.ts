import { invoke, type InvokeArgs } from '@tauri-apps/api/core';
import type { HealthStatus } from '@/types/contracts';

export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

export async function invokeCommand<T>(command: string, args?: InvokeArgs): Promise<T> {
  return invoke<T>(command, args);
}

export async function healthCheck(): Promise<HealthStatus> {
  return invokeCommand<HealthStatus>('health_check');
}
