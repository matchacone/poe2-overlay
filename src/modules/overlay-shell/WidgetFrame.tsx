import { useCallback, useEffect, useRef, type PointerEvent as ReactPointerEvent, type ReactNode } from 'react';
import { Pin, PinOff } from 'lucide-react';
import { saveLayouts, setOverlayInteractive } from '@/lib/ipc';
import { useOverlayStore } from '@/lib/store';
import {
  MAX_WIDGET_OPACITY,
  MIN_WIDGET_OPACITY,
  WIDGET_SCALE_PRESETS,
  clampOpacity,
  clampWidgetPosition,
} from './layout';

export interface WidgetFrameRenderProps {
  onDragStart: (event: ReactPointerEvent<HTMLElement>) => void;
  isDragging: boolean;
}

interface WidgetFrameProps {
  widgetId: string;
  label: string;
  editMode: boolean;
  children: (props: WidgetFrameRenderProps) => ReactNode;
}

interface DragOrigin {
  pointerId: number;
  startClientX: number;
  startClientY: number;
  startX: number;
  startY: number;
  captureEl: HTMLElement | null;
}

export function WidgetFrame({ widgetId, label, editMode, children }: WidgetFrameProps) {
  const layout = useOverlayStore((s) => s.layouts.find((w) => w.id === widgetId));
  const updateWidgetLayout = useOverlayStore((s) => s.updateWidgetLayout);

  const frameRef = useRef<HTMLDivElement | null>(null);
  const dragRef = useRef<DragOrigin | null>(null);

  const measureScaledSize = useCallback(() => {
    const el = frameRef.current;
    const scale = layout?.scale ?? 1;
    if (!el) {
      return { width: layout?.width ?? 0, height: layout?.height ?? 0 };
    }
    return {
      width: el.offsetWidth * scale,
      height: el.offsetHeight * scale,
    };
  }, [layout?.height, layout?.scale, layout?.width]);

  // Keep widget inside the overlay whenever PoE 2 resizes (e.g. 1280x720 -> 1920x1080).
  useEffect(() => {
    if (!layout) {
      return;
    }

    const handleResize = () => {
      const size = measureScaledSize();
      const clamped = clampWidgetPosition(layout.x, layout.y, size.width, size.height, {
        width: window.innerWidth,
        height: window.innerHeight,
      });
      if (clamped.x !== layout.x || clamped.y !== layout.y) {
        updateWidgetLayout(widgetId, clamped);
      }
    };

    window.addEventListener('resize', handleResize);
    return () => window.removeEventListener('resize', handleResize);
  }, [layout, measureScaledSize, updateWidgetLayout, widgetId]);

  const handleDragStart = useCallback(
    (event: ReactPointerEvent<HTMLElement>) => {
      if (!layout || event.button !== 0) {
        return;
      }

      event.preventDefault();
      event.stopPropagation();

      const captureEl = event.currentTarget;
      if (typeof captureEl.setPointerCapture === 'function') {
        try {
          captureEl.setPointerCapture(event.pointerId);
        } catch {
          // Ignore synthetic pointer events in tests.
        }
      }

      dragRef.current = {
        pointerId: event.pointerId,
        startClientX: event.clientX,
        startClientY: event.clientY,
        startX: layout.x,
        startY: layout.y,
        captureEl,
      };

      void setOverlayInteractive(true, false);
    },
    [layout],
  );

  const handlePointerMove = useCallback(
    (event: PointerEvent) => {
      const drag = dragRef.current;
      if (!drag || event.pointerId !== drag.pointerId) {
        return;
      }

      const deltaX = event.clientX - drag.startClientX;
      const deltaY = event.clientY - drag.startClientY;
      const size = measureScaledSize();
      const clamped = clampWidgetPosition(
        drag.startX + deltaX,
        drag.startY + deltaY,
        size.width,
        size.height,
        {
          width: window.innerWidth,
          height: window.innerHeight,
        },
      );

      updateWidgetLayout(widgetId, clamped);
    },
    [measureScaledSize, updateWidgetLayout, widgetId],
  );

  const finishDrag = useCallback(
    (event: PointerEvent) => {
      const drag = dragRef.current;
      if (!drag || event.pointerId !== drag.pointerId) {
        return;
      }

      if (drag.captureEl && typeof drag.captureEl.releasePointerCapture === 'function') {
        try {
          drag.captureEl.releasePointerCapture(drag.pointerId);
        } catch {
          // Ignore already-released pointers.
        }
      }

      dragRef.current = null;
      const latestLayouts = useOverlayStore.getState().layouts;
      void saveLayouts(latestLayouts);

      if (!editMode) {
        void setOverlayInteractive(false, false);
      }
    },
    [editMode],
  );

  useEffect(() => {
    window.addEventListener('pointermove', handlePointerMove);
    window.addEventListener('pointerup', finishDrag);
    window.addEventListener('pointercancel', finishDrag);
    return () => {
      window.removeEventListener('pointermove', handlePointerMove);
      window.removeEventListener('pointerup', finishDrag);
      window.removeEventListener('pointercancel', finishDrag);
    };
  }, [finishDrag, handlePointerMove]);

  if (!layout || (!layout.enabled && !editMode)) {
    return null;
  }

  const persistPatch = (patch: { pinned?: boolean; opacity?: number; scale?: number }) => {
    const next = updateWidgetLayout(widgetId, patch);
    void saveLayouts(next);
  };

  return (
    <div
      ref={frameRef}
      data-hit-rect={widgetId}
      data-testid={`widget-frame-${widgetId}`}
      style={{
        position: 'fixed',
        left: `${layout.x}px`,
        top: `${layout.y}px`,
        opacity: layout.opacity,
        transform: `scale(${layout.scale})`,
        transformOrigin: 'top left',
      }}
      className={`pointer-events-auto ${
        editMode ? 'rounded ring-1 ring-dashed ring-[var(--poe-border-strong)]' : ''
      }`}
    >
      {children({
        onDragStart: handleDragStart,
        isDragging: dragRef.current !== null,
      })}

      {editMode ? (
        <div
          className="poe-panel poe-panel-elevated mt-1.5 flex items-center gap-3 px-2.5 py-1.5 text-[11px]"
          data-testid={`widget-controls-${widgetId}`}
        >
          <span className="font-medium text-[var(--poe-accent-bright)]">{label}</span>

          <button
            type="button"
            onClick={() => persistPatch({ pinned: !layout.pinned })}
            aria-pressed={layout.pinned}
            className="inline-flex items-center gap-1 rounded border border-[var(--poe-border)] px-1.5 py-0.5 text-[var(--poe-text-muted)] hover:text-[var(--poe-text)]"
          >
            {layout.pinned ? <Pin className="h-3 w-3" /> : <PinOff className="h-3 w-3" />}
            <span>{layout.pinned ? 'Pinned' : 'Unpinned'}</span>
          </button>

          <label className="poe-tabular flex items-center gap-1.5 text-[var(--poe-text-muted)]">
            <span>Opacity</span>
            <input
              type="range"
              aria-label={`${label} opacity`}
              min={MIN_WIDGET_OPACITY}
              max={MAX_WIDGET_OPACITY}
              step={0.05}
              value={layout.opacity}
              onChange={(e) => persistPatch({ opacity: clampOpacity(Number(e.target.value)) })}
              className="w-16 accent-[var(--poe-accent)]"
            />
            <span>{Math.round(layout.opacity * 100)}%</span>
          </label>

          <div
            className="poe-tabular flex items-center gap-1 text-[var(--poe-text-muted)]"
            role="group"
            aria-label={`${label} scale`}
          >
            <span className="mr-0.5">Scale</span>
            {WIDGET_SCALE_PRESETS.map((preset) => {
              const active = Math.abs(layout.scale - preset) < 0.001;
              return (
                <button
                  key={preset}
                  type="button"
                  aria-pressed={active}
                  onClick={() => persistPatch({ scale: preset })}
                  className={`rounded border px-1.5 py-0.5 transition-colors ${
                    active
                      ? 'border-[var(--poe-border-strong)] bg-[var(--poe-accent)]/20 text-[var(--poe-accent-bright)]'
                      : 'border-transparent hover:bg-[var(--poe-surface-subtle)] hover:text-[var(--poe-text)]'
                  }`}
                >
                  {Math.round(preset * 100)}%
                </button>
              );
            })}
          </div>
        </div>
      ) : null}
    </div>
  );
}
