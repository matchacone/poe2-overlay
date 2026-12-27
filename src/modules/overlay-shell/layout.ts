import type { ViewportSize, WidgetLayout } from '@/types/contracts';

export const MIN_WIDGET_OPACITY = 0.25;
export const MAX_WIDGET_OPACITY = 1.0;
export const MIN_WIDGET_SCALE = 0.75;
export const MAX_WIDGET_SCALE = 1.5;
export const WIDGET_SCALE_PRESETS = [0.75, 0.9, 1.0, 1.15, 1.25, 1.5] as const;

export const DEFAULT_WIDGET_LAYOUTS: readonly WidgetLayout[] = [
  {
    id: 'toolbar',
    enabled: true,
    pinned: true,
    x: 320,
    y: 16,
    width: 640,
    height: null,
    opacity: 1,
    scale: 1,
  },
  {
    id: 'currency-ticker',
    enabled: true,
    pinned: true,
    x: 980,
    y: 16,
    width: 280,
    height: null,
    opacity: 0.95,
    scale: 1,
  },
];

function round1(value: number): number {
  return Math.round(value * 10) / 10;
}

export function clampOpacity(value: number): number {
  if (!Number.isFinite(value)) {
    return 1;
  }
  return Math.min(MAX_WIDGET_OPACITY, Math.max(MIN_WIDGET_OPACITY, value));
}

export function clampScale(value: number): number {
  if (!Number.isFinite(value)) {
    return 1;
  }
  return Math.min(MAX_WIDGET_SCALE, Math.max(MIN_WIDGET_SCALE, value));
}

/** Keeps a floating widget fully inside the visible overlay viewport. */
export function clampWidgetPosition(
  x: number,
  y: number,
  widgetWidth: number,
  widgetHeight: number,
  viewport: ViewportSize,
  margin = 8,
): { x: number; y: number } {
  const safeWidth = Number.isFinite(widgetWidth) && widgetWidth > 0 ? widgetWidth : 0;
  const safeHeight = Number.isFinite(widgetHeight) && widgetHeight > 0 ? widgetHeight : 0;
  const maxX = Math.max(margin, viewport.width - safeWidth - margin);
  const maxY = Math.max(margin, viewport.height - safeHeight - margin);
  const clampedX = Math.min(maxX, Math.max(margin, Number.isFinite(x) ? x : margin));
  const clampedY = Math.min(maxY, Math.max(margin, Number.isFinite(y) ? y : margin));

  return {
    x: round1(clampedX),
    y: round1(clampedY),
  };
}

export function cloneDefaultLayouts(): WidgetLayout[] {
  return DEFAULT_WIDGET_LAYOUTS.map((layout) => ({ ...layout }));
}

export function mergeWithDefaultLayouts(saved: WidgetLayout[]): WidgetLayout[] {
  const seen = new Set<string>();
  const merged: WidgetLayout[] = [];

  for (const layout of saved) {
    if (!layout.id || seen.has(layout.id)) {
      continue;
    }
    seen.add(layout.id);
    merged.push({
      ...layout,
      opacity: clampOpacity(layout.opacity),
      scale: clampScale(layout.scale),
    });
  }

  for (const fallback of DEFAULT_WIDGET_LAYOUTS) {
    if (!seen.has(fallback.id)) {
      merged.push({ ...fallback });
    }
  }

  return merged;
}

export function serializeLayouts(layouts: WidgetLayout[]): string {
  return JSON.stringify(layouts, null, 2);
}

function isValidWidgetLayout(value: unknown): value is WidgetLayout {
  if (typeof value !== 'object' || value === null || Array.isArray(value)) {
    return false;
  }
  const candidate = value as Record<string, unknown>;
  return (
    typeof candidate.id === 'string' &&
    candidate.id.trim().length > 0 &&
    typeof candidate.enabled === 'boolean' &&
    typeof candidate.pinned === 'boolean' &&
    typeof candidate.x === 'number' &&
    Number.isFinite(candidate.x) &&
    typeof candidate.y === 'number' &&
    Number.isFinite(candidate.y) &&
    typeof candidate.width === 'number' &&
    Number.isFinite(candidate.width) &&
    candidate.width >= 0 &&
    typeof candidate.opacity === 'number' &&
    Number.isFinite(candidate.opacity) &&
    typeof candidate.scale === 'number' &&
    Number.isFinite(candidate.scale)
  );
}

export function parseLayoutsJson(raw: string): WidgetLayout[] | null {
  try {
    const parsed: unknown = JSON.parse(raw);
    if (!Array.isArray(parsed) || !parsed.every(isValidWidgetLayout)) {
      return null;
    }
    return mergeWithDefaultLayouts(parsed);
  } catch {
    return null;
  }
}
