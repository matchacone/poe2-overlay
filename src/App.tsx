import { useEffect } from 'react';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { healthCheck, isTauriRuntime } from '@/lib/ipc';
import { useOverlayStore } from '@/lib/store';
import {
  DemoPreviewStage,
  DemoToolbar,
  applyThemePack,
  getThemeById,
} from '@/modules/overlay-shell';
import type { DemoBackdropMode } from '@/types/contracts';

const BACKDROP_STYLES: Record<Exclude<DemoBackdropMode, 'transparent'>, string> = {
  'dark-scene':
    'radial-gradient(circle at 25% 20%, #2c2620 0%, #171513 48%, #0a0909 100%)',
  'bright-scene':
    'linear-gradient(135deg, #d7cbb8 0%, #ece4d5 48%, #c7b8a0 100%)',
};

export function App() {
  const demoMode = useOverlayStore((s) => s.demoMode);
  const activeThemeId = useOverlayStore((s) => s.activeThemeId);
  const demoBackdrop = useOverlayStore((s) => s.demoBackdrop);
  const setHealth = useOverlayStore((s) => s.setHealth);
  const inTauri = isTauriRuntime();

  useEffect(() => {
    applyThemePack(getThemeById(activeThemeId));
  }, [activeThemeId]);

  useEffect(() => {
    if (!inTauri) {
      return;
    }

    let cancelled = false;
    void healthCheck()
      .then((status) => {
        if (!cancelled) {
          setHealth(status);
        }
      })
      .catch((err: unknown) => {
        console.error('health_check failed:', err);
      });

    return () => {
      cancelled = true;
    };
  }, [inTauri, setHealth]);

  const handleClose = () => {
    if (!inTauri) {
      return;
    }
    void getCurrentWindow().close();
  };

  return (
    <main className="pointer-events-none relative flex h-full w-full flex-col p-4">
      {demoMode && demoBackdrop !== 'transparent' ? (
        <div
          aria-hidden="true"
          data-testid="demo-backdrop"
          data-backdrop={demoBackdrop}
          className="pointer-events-none fixed inset-0 -z-10 transition-colors duration-200"
          style={{ background: BACKDROP_STYLES[demoBackdrop] }}
        />
      ) : null}

      <div className="flex w-full justify-end">
        <DemoToolbar inTauri={inTauri} onClose={handleClose} />
      </div>

      <DemoPreviewStage />
    </main>
  );
}

export default App;
