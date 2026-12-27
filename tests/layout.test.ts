import { createElement } from 'react';
import { fireEvent, render, screen } from '@testing-library/react';
import { beforeEach, describe, expect, it } from 'vitest';
import { useOverlayStore } from '@/lib/store';
import {
  MAX_WIDGET_OPACITY,
  MAX_WIDGET_SCALE,
  MIN_WIDGET_OPACITY,
  MIN_WIDGET_SCALE,
  WidgetFrame,
  clampOpacity,
  clampScale,
  clampWidgetPosition,
  cloneDefaultLayouts,
  mergeWithDefaultLayouts,
  parseLayoutsJson,
  serializeLayouts,
} from '@/modules/overlay-shell';

describe('layout helpers and WidgetFrame dragging', () => {
  beforeEach(() => {
    useOverlayStore.setState({
      layouts: cloneDefaultLayouts(),
    });
  });

  it('clamps widget coordinates inside 1080p and 720p viewports', () => {
    expect(clampWidgetPosition(-50, -20, 400, 40, { width: 1920, height: 1080 })).toEqual({
      x: 8,
      y: 8,
    });

    expect(clampWidgetPosition(1800, 1060, 400, 40, { width: 1920, height: 1080 })).toEqual({
      x: 1512,
      y: 1032,
    });

    expect(clampWidgetPosition(999, 999, 640, 40, { width: 1280, height: 720 })).toEqual({
      x: 632,
      y: 672,
    });

    expect(clampWidgetPosition(100, 100, 1400, 40, { width: 1280, height: 720 })).toEqual({
      x: 8,
      y: 100,
    });
  });

  it('clamps opacity and scale values into supported ranges', () => {
    expect(clampOpacity(0.01)).toBe(MIN_WIDGET_OPACITY);
    expect(clampOpacity(5)).toBe(MAX_WIDGET_OPACITY);
    expect(clampScale(0.1)).toBe(MIN_WIDGET_SCALE);
    expect(clampScale(4)).toBe(MAX_WIDGET_SCALE);
  });

  it('serializes, parses, and merges layouts while rejecting corrupt JSON', () => {
    const custom = [
      {
        id: 'toolbar',
        enabled: true,
        pinned: false,
        x: 42,
        y: 24,
        width: 500,
        height: null,
        opacity: 0.9,
        scale: 1.05,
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
    const json = serializeLayouts(custom);
    expect(parseLayoutsJson(json)).toEqual(custom);
    expect(parseLayoutsJson('{corrupt')).toBeNull();
    expect(parseLayoutsJson('[{"id": ""}]')).toBeNull();

    const merged = mergeWithDefaultLayouts([]);
    expect(merged.some((w) => w.id === 'toolbar')).toBe(true);
    expect(merged.some((w) => w.id === 'currency-ticker')).toBe(true);
  });

  it('drags WidgetFrame via pointer events and updates store coordinates', () => {
    render(
      createElement(WidgetFrame, {
        widgetId: 'toolbar',
        label: 'Toolbar',
        editMode: true,
        children: ({ onDragStart }) =>
          createElement('button', { type: 'button', onPointerDown: onDragStart }, 'Drag handle'),
      }),
    );

    const handle = screen.getByRole('button', { name: 'Drag handle' });
    fireEvent.pointerDown(handle, { button: 0, pointerId: 1, clientX: 320, clientY: 16 });
    fireEvent.pointerMove(window, { pointerId: 1, clientX: 420, clientY: 96 });
    fireEvent.pointerUp(window, { pointerId: 1, clientX: 420, clientY: 96 });

    const toolbar = useOverlayStore.getState().layouts.find((w) => w.id === 'toolbar');
    expect(toolbar?.x).toBe(420);
    expect(toolbar?.y).toBe(96);
  });

  it('switches widget scale using discrete preset buttons', () => {
    render(
      createElement(WidgetFrame, {
        widgetId: 'toolbar',
        label: 'Toolbar',
        editMode: true,
        children: () => createElement('div', null, 'Toolbar content'),
      }),
    );

    const scale125 = screen.getByRole('button', { name: '125%' });
    expect(scale125).toHaveAttribute('aria-pressed', 'false');

    fireEvent.click(scale125);

    const toolbar = useOverlayStore.getState().layouts.find((w) => w.id === 'toolbar');
    expect(toolbar?.scale).toBe(1.25);
    expect(scale125).toHaveAttribute('aria-pressed', 'true');
  });
});
