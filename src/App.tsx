import { useEffect } from 'react';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { X } from 'lucide-react';
import { healthCheck, isTauriRuntime } from '@/lib/ipc';
import { useOverlayStore } from '@/lib/store';

export function App() {
  const health = useOverlayStore((s) => s.health);
  const demoMode = useOverlayStore((s) => s.demoMode);
  const setHealth = useOverlayStore((s) => s.setHealth);
  const inTauri = isTauriRuntime();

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
    <main className="pointer-events-none flex h-full w-full items-start justify-end p-4">
      <div
        className="pointer-events-auto flex items-center gap-3 rounded-md border border-[#c9a25e]/45 bg-[#0d0e11]/90 px-3 py-2 text-xs text-[#eae4d7] shadow-lg backdrop-blur-sm"
        data-testid="overlay-status-pill"
      >
        <span className="inline-block h-2 w-2 rounded-full bg-[#4fa87a]" aria-hidden="true" />
        <span className="font-semibold tracking-wide text-[#e3c382]">
          {health ? `${health.appName} v${health.version}` : 'poe2-overlay v0.1.0'}
        </span>
        <span className="text-[#a49f93]">
          {demoMode ? 'Demo' : 'Live'} • {health ? `${health.modules.length} modules ready` : 'UI shell'}
        </span>
        {inTauri ? (
          <button
            type="button"
            onClick={handleClose}
            aria-label="Close overlay"
            className="ml-1 rounded p-0.5 text-[#a49f93] transition-colors hover:bg-[#16181d] hover:text-[#eae4d7]"
          >
            <X className="h-3.5 w-3.5" />
          </button>
        ) : null}
      </div>
    </main>
  );
}

export default App;
