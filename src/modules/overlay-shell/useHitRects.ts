import { useEffect } from 'react';
import { isTauriRuntime, setHitRects } from '@/lib/ipc';
import type { HitRect } from '@/types/contracts';

/** Collects visible DOM rectangles flagged with `data-hit-rect` for OS click-through hit-testing. */
export function collectHitRects(root: ParentNode = document): HitRect[] {
  const nodes = root.querySelectorAll<HTMLElement>('[data-hit-rect]');
  const rects: HitRect[] = [];

  for (const node of nodes) {
    const box = node.getBoundingClientRect();
    if (box.width > 0 && box.height > 0) {
      rects.push({
        x: Math.round(box.left * 10) / 10,
        y: Math.round(box.top * 10) / 10,
        width: Math.round(box.width * 10) / 10,
        height: Math.round(box.height * 10) / 10,
      });
    }
  }

  return rects;
}

function rectsEqual(a: HitRect[], b: HitRect[]): boolean {
  if (a.length !== b.length) {
    return false;
  }
  return a.every(
    (rect, index) =>
      rect.x === b[index].x &&
      rect.y === b[index].y &&
      rect.width === b[index].width &&
      rect.height === b[index].height,
  );
}

/** Tracks `[data-hit-rect]` elements and syncs interactive regions to the Rust backend. */
export function useHitRects(): void {
  useEffect(() => {
    if (!isTauriRuntime()) {
      return;
    }

    let rafId: number | null = null;
    let lastRects: HitRect[] = [];
    const resizeObserver =
      typeof ResizeObserver !== 'undefined' ? new ResizeObserver(scheduleSync) : null;

    function syncNow() {
      rafId = null;
      const nodes = document.querySelectorAll<HTMLElement>('[data-hit-rect]');
      if (resizeObserver) {
        resizeObserver.disconnect();
        for (const node of nodes) {
          resizeObserver.observe(node);
        }
      }

      const nextRects = collectHitRects(document);
      if (!rectsEqual(lastRects, nextRects)) {
        lastRects = nextRects;
        void setHitRects(nextRects);
      }
    }

    function scheduleSync() {
      if (rafId !== null) {
        return;
      }
      rafId = window.requestAnimationFrame(syncNow);
    }

    const mutationObserver = new MutationObserver(scheduleSync);
    mutationObserver.observe(document.body, {
      childList: true,
      subtree: true,
      attributes: true,
      attributeFilter: ['data-hit-rect', 'class', 'style'],
    });

    window.addEventListener('resize', scheduleSync);
    syncNow();

    return () => {
      if (rafId !== null) {
        window.cancelAnimationFrame(rafId);
      }
      mutationObserver.disconnect();
      resizeObserver?.disconnect();
      window.removeEventListener('resize', scheduleSync);
      void setHitRects([]);
    };
  }, []);
}
