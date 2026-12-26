import { describe, expect, it, vi } from 'vitest';
import { collectHitRects } from '@/modules/overlay-shell/useHitRects';

function mockElementRect(el: HTMLElement, rect: DOMRectInit): void {
  vi.spyOn(el, 'getBoundingClientRect').mockReturnValue({
    x: rect.x ?? 0,
    y: rect.y ?? 0,
    width: rect.width ?? 0,
    height: rect.height ?? 0,
    top: rect.y ?? 0,
    left: rect.x ?? 0,
    right: (rect.x ?? 0) + (rect.width ?? 0),
    bottom: (rect.y ?? 0) + (rect.height ?? 0),
    toJSON: () => ({}),
  });
}

describe('collectHitRects', () => {
  it('collects only non-zero [data-hit-rect] elements', () => {
    const container = document.createElement('div');
    const toolbar = document.createElement('div');
    toolbar.setAttribute('data-hit-rect', 'toolbar');
    mockElementRect(toolbar, { x: 100.24, y: 16.56, width: 420.1, height: 36.8 });

    const hidden = document.createElement('div');
    hidden.setAttribute('data-hit-rect', 'hidden');
    mockElementRect(hidden, { x: 0, y: 0, width: 0, height: 0 });

    const ignored = document.createElement('div');
    mockElementRect(ignored, { x: 20, y: 20, width: 200, height: 200 });

    container.append(toolbar, hidden, ignored);

    expect(collectHitRects(container)).toEqual([
      { x: 100.2, y: 16.6, width: 420.1, height: 36.8 },
    ]);
  });
});
