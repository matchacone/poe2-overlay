import { useEffect, useMemo, useState } from 'react';
import { Copy, Download, RefreshCw, Settings, Upload, X } from 'lucide-react';
import {
  exportConfigBundle,
  getLeagues,
  importConfigBundle,
  isTauriRuntime,
  setDemoMode as setDemoModeIpc,
  setOverlayInteractive,
  updateSettings,
} from '@/lib/ipc';
import { useOverlayStore } from '@/lib/store';
import type { AppSettings, ConfigBundle, HotkeyBindings } from '@/types/contracts';
import { ThemeEditor } from './ThemeEditor';
import { mergeWithDefaultLayouts } from './layout';
import { validateThemePack } from './themes';

const HOTKEY_FIELDS: ReadonlyArray<{ key: keyof HotkeyBindings; label: string }> = [
  { key: 'priceCheck', label: 'Price Check' },
  { key: 'currencyExchange', label: 'Currency Exchange' },
  { key: 'gearCompare', label: 'Gear Compare' },
  { key: 'editLayout', label: 'Edit Layout' },
];

const FALLBACK_SETTINGS: AppSettings = {
  league: 'Standard',
  demoMode: true,
  activeThemeId: 'poe2-native-dark',
  activeProfileId: 'starter-balanced',
  hotkeys: {
    priceCheck: 'Ctrl+D',
    currencyExchange: 'Ctrl+E',
    gearCompare: 'Ctrl+Shift+D',
    editLayout: 'Ctrl+Shift+L',
  },
  tickerPairs: [
    ['divine', 'exalted'],
    ['chaos', 'exalted'],
  ],
  displayCurrency: 'exalted',
  cacheTtlSeconds: { currency: 300, uniques: 600 },
  customCss: '',
};

function findDuplicateHotkey(hotkeys: HotkeyBindings): string | null {
  const seen = new Set<string>();
  for (const field of HOTKEY_FIELDS) {
    const val = hotkeys[field.key].trim().toLowerCase();
    if (!val) {
      return `${field.label} hotkey cannot be empty.`;
    }
    if (seen.has(val)) {
      return `Duplicate hotkey binding detected: ${hotkeys[field.key].trim()}`;
    }
    seen.add(val);
  }
  return null;
}

export function SettingsDrawer() {
  const settingsOpen = useOverlayStore((s) => s.settingsOpen);
  const settings = useOverlayStore((s) => s.settings) ?? FALLBACK_SETTINGS;
  const leagues = useOverlayStore((s) => s.leagues);
  const layouts = useOverlayStore((s) => s.layouts);
  const statProfiles = useOverlayStore((s) => s.statProfiles);
  const customThemes = useOverlayStore((s) => s.customThemes);
  const customCss = useOverlayStore((s) => s.customCss);
  const demoMode = useOverlayStore((s) => s.demoMode);

  const setSettingsOpen = useOverlayStore((s) => s.setSettingsOpen);
  const setSettings = useOverlayStore((s) => s.setSettings);
  const setLeagues = useOverlayStore((s) => s.setLeagues);
  const setLayouts = useOverlayStore((s) => s.setLayouts);
  const setStatProfiles = useOverlayStore((s) => s.setStatProfiles);
  const setCustomThemes = useOverlayStore((s) => s.setCustomThemes);
  const setCustomCss = useOverlayStore((s) => s.setCustomCss);
  const setActiveThemeId = useOverlayStore((s) => s.setActiveThemeId);
  const setDemoMode = useOverlayStore((s) => s.setDemoMode);
  const setToast = useOverlayStore((s) => s.setToast);

  const [hotkeysDraft, setHotkeysDraft] = useState<HotkeyBindings>(settings.hotkeys);
  const [bundleText, setBundleText] = useState('');
  const [bundleError, setBundleError] = useState<string | null>(null);
  const [refreshingLeagues, setRefreshingLeagues] = useState(false);

  useEffect(() => {
    setHotkeysDraft(settings.hotkeys);
  }, [settings.hotkeys]);

  useEffect(() => {
    if (!settingsOpen) {
      return;
    }
    void setOverlayInteractive(true, false);

    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        setSettingsOpen(false);
        void setOverlayInteractive(false, true);
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [setSettingsOpen, settingsOpen]);

  const hotkeyError = useMemo(() => findDuplicateHotkey(hotkeysDraft), [hotkeysDraft]);

  if (!settingsOpen) {
    return null;
  }

  const handleClose = () => {
    setSettingsOpen(false);
    void setOverlayInteractive(false, true);
  };

  const persistSettings = (patch: Partial<AppSettings>) => {
    const updated: AppSettings = { ...settings, ...patch };
    setSettings(updated);
    void updateSettings(updated).catch((err: unknown) => {
      setToast({
        level: 'warn',
        message: err instanceof Error ? err.message : 'Failed to save settings.',
      });
    });
  };

  const handleSaveHotkeys = () => {
    if (hotkeyError) {
      return;
    }
    persistSettings({ hotkeys: hotkeysDraft });
    setToast({ level: 'info', message: 'Hotkeys saved.' });
  };

  const handleRefreshLeagues = async () => {
    setRefreshingLeagues(true);
    try {
      const next = await getLeagues(true);
      setLeagues(next);
    } finally {
      setRefreshingLeagues(false);
    }
  };

  const handleExportBundle = async () => {
    setBundleError(null);
    if (isTauriRuntime()) {
      try {
        const json = await exportConfigBundle();
        setBundleText(json);
        return;
      } catch (err: unknown) {
        setBundleError(err instanceof Error ? err.message : 'Failed to export config bundle.');
        return;
      }
    }
    const localBundle: ConfigBundle = {
      version: 1,
      exportedAt: new Date().toISOString(),
      settings: { ...settings, customCss },
      layouts,
      statProfiles,
      customThemes,
    };
    setBundleText(JSON.stringify(localBundle, null, 2));
  };

  const handleCopyBundle = () => {
    if (!bundleText.trim() || !navigator.clipboard) {
      return;
    }
    void navigator.clipboard.writeText(bundleText).then(() => {
      setToast({ level: 'info', message: 'Config bundle copied to clipboard.' });
    });
  };

  const applyBundleLocally = (bundle: ConfigBundle) => {
    setSettings(bundle.settings);
    setDemoMode(bundle.settings.demoMode);
    setActiveThemeId(bundle.settings.activeThemeId);
    setCustomCss(bundle.settings.customCss ?? '');
    setLayouts(mergeWithDefaultLayouts(bundle.layouts));
    if (Array.isArray(bundle.statProfiles) && bundle.statProfiles.length > 0) {
      setStatProfiles(bundle.statProfiles);
    }
    if (Array.isArray(bundle.customThemes)) {
      setCustomThemes(bundle.customThemes);
    }
    setHotkeysDraft(bundle.settings.hotkeys);
  };

  const handleImportBundle = async () => {
    setBundleError(null);
    let parsed: unknown;
    try {
      parsed = JSON.parse(bundleText);
    } catch {
      setBundleError('Invalid JSON syntax.');
      return;
    }

    if (typeof parsed !== 'object' || parsed === null || Array.isArray(parsed)) {
      setBundleError('Config bundle must be a JSON object.');
      return;
    }

    const candidate = parsed as Partial<ConfigBundle>;
    if (!candidate.settings || !Array.isArray(candidate.layouts)) {
      setBundleError('Config bundle must include "settings" and "layouts".');
      return;
    }
    const dupErr = findDuplicateHotkey(candidate.settings.hotkeys);
    if (dupErr) {
      setBundleError(dupErr);
      return;
    }
    if (Array.isArray(candidate.customThemes)) {
      try {
        candidate.customThemes.forEach((t) => validateThemePack(t));
      } catch (err: unknown) {
        setBundleError(err instanceof Error ? err.message : 'Invalid custom theme in bundle.');
        return;
      }
    }

    if (isTauriRuntime()) {
      try {
        const restored = await importConfigBundle(bundleText);
        applyBundleLocally(restored);
        setToast({ level: 'info', message: 'Config bundle restored.' });
      } catch (err: unknown) {
        setBundleError(err instanceof Error ? err.message : 'Failed to import config bundle.');
      }
      return;
    }

    applyBundleLocally(candidate as ConfigBundle);
    setToast({ level: 'info', message: 'Config bundle restored.' });
  };

  const leagueOptions =
    leagues.length > 0
      ? leagues
      : [{ id: settings.league ?? 'Standard', text: settings.league ?? 'Standard', realm: 'poe2', isStale: true }];

  return (
    <div
      className="pointer-events-auto fixed inset-0 z-50 flex justify-end bg-black/40"
      data-testid="settings-drawer-backdrop"
    >
      <aside
        role="dialog"
        aria-modal="true"
        aria-label="Settings"
        data-testid="settings-drawer"
        data-hit-rect="settings-drawer"
        className="poe-panel poe-panel-elevated flex h-full w-full max-w-md flex-col overflow-hidden rounded-none border-y-0 border-r-0 text-xs"
      >
        <header className="flex items-center justify-between border-b border-[var(--poe-border)] px-4 py-3">
          <div className="flex items-center gap-2">
            <Settings className="h-4 w-4 text-[var(--poe-accent)]" />
            <h2 className="poe-heading text-sm font-semibold text-[var(--poe-accent-bright)]">
              Settings
            </h2>
          </div>
          <button
            type="button"
            onClick={handleClose}
            aria-label="Close settings"
            className="rounded p-1 text-[var(--poe-text-muted)] hover:bg-[var(--poe-surface-subtle)] hover:text-[var(--poe-text)]"
          >
            <X className="h-4 w-4" />
          </button>
        </header>

        <div className="flex-1 space-y-5 overflow-y-auto px-4 py-4">
          {/* General */}
          <section className="space-y-2.5">
            <h3 className="text-[10px] font-semibold uppercase tracking-wider text-[var(--poe-text-muted)]">
              General
            </h3>
            <div className="flex items-center justify-between gap-2">
              <span className="text-[var(--poe-text)]">League</span>
              <div className="flex items-center gap-1.5">
                <select
                  aria-label="Active league"
                  value={settings.league ?? 'Standard'}
                  onChange={(e) => persistSettings({ league: e.target.value })}
                  className="rounded border border-[var(--poe-border)] bg-[var(--poe-surface-subtle)] px-2 py-1 text-[11px] text-[var(--poe-text)]"
                >
                  {leagueOptions.map((l) => (
                    <option key={l.id} value={l.id}>
                      {l.text || l.id}
                    </option>
                  ))}
                </select>
                <button
                  type="button"
                  onClick={() => void handleRefreshLeagues()}
                  disabled={refreshingLeagues}
                  aria-label="Refresh leagues"
                  className="rounded border border-[var(--poe-border)] p-1 text-[var(--poe-text-muted)] hover:text-[var(--poe-text)]"
                >
                  <RefreshCw className={`h-3.5 w-3.5 ${refreshingLeagues ? 'animate-spin' : ''}`} />
                </button>
              </div>
            </div>

            <div className="flex items-center justify-between gap-2">
              <span className="text-[var(--poe-text)]">Display Currency</span>
              <div className="flex gap-1" role="group" aria-label="Display currency">
                {(['exalted', 'divine'] as const).map((curr) => (
                  <button
                    key={curr}
                    type="button"
                    aria-pressed={settings.displayCurrency === curr}
                    onClick={() => persistSettings({ displayCurrency: curr })}
                    className={`rounded border px-2.5 py-0.5 text-[11px] capitalize ${
                      settings.displayCurrency === curr
                        ? 'border-[var(--poe-border-strong)] bg-[var(--poe-accent)]/20 text-[var(--poe-accent-bright)]'
                        : 'border-[var(--poe-border)] text-[var(--poe-text-muted)]'
                    }`}
                  >
                    {curr}
                  </button>
                ))}
              </div>
            </div>

            <div className="flex items-center justify-between gap-2">
              <span className="text-[var(--poe-text)]">Demo / Sandbox Mode</span>
              <button
                type="button"
                aria-pressed={demoMode}
                onClick={() => {
                  const next = !demoMode;
                  setDemoMode(next);
                  persistSettings({ demoMode: next });
                  void setDemoModeIpc(next);
                }}
                className={`rounded border px-2.5 py-0.5 text-[11px] ${
                  demoMode
                    ? 'border-[var(--poe-border-strong)] bg-[var(--poe-accent)]/20 text-[var(--poe-accent-bright)]'
                    : 'border-[var(--poe-border)] text-[var(--poe-text-muted)]'
                }`}
              >
                {demoMode ? 'Enabled' : 'Disabled'}
              </button>
            </div>
          </section>

          {/* Hotkeys */}
          <section className="space-y-2 border-t border-[var(--poe-border)] pt-4">
            <h3 className="text-[10px] font-semibold uppercase tracking-wider text-[var(--poe-text-muted)]">
              Global Hotkeys
            </h3>
            <div className="space-y-1.5">
              {HOTKEY_FIELDS.map(({ key, label }) => (
                <label key={key} className="flex items-center justify-between gap-2">
                  <span className="text-[var(--poe-text)]">{label}</span>
                  <input
                    type="text"
                    aria-label={`${label} hotkey`}
                    value={hotkeysDraft[key]}
                    onChange={(e) =>
                      setHotkeysDraft((prev) => ({ ...prev, [key]: e.target.value }))
                    }
                    className="w-36 rounded border border-[var(--poe-border)] bg-black/25 px-2 py-1 text-right text-[11px] text-[var(--poe-text)] focus:border-[var(--poe-border-strong)] focus:outline-none"
                  />
                </label>
              ))}
            </div>
            {hotkeyError ? (
              <p
                data-testid="hotkey-duplicate-warning"
                className="text-[11px]"
                style={{ color: 'var(--poe-bad)' }}
              >
                {hotkeyError}
              </p>
            ) : null}
            <button
              type="button"
              onClick={handleSaveHotkeys}
              disabled={Boolean(hotkeyError)}
              className="rounded border border-[var(--poe-border-strong)] bg-[var(--poe-accent)]/15 px-3 py-1 text-[11px] text-[var(--poe-accent-bright)] hover:bg-[var(--poe-accent)]/25 disabled:opacity-50"
            >
              Save Keybinds
            </button>
          </section>

          {/* Themes & Custom CSS */}
          <section className="border-t border-[var(--poe-border)] pt-4">
            <ThemeEditor />
          </section>

          {/* Config Bundle */}
          <section className="space-y-2 border-t border-[var(--poe-border)] pt-4">
            <h3 className="text-[10px] font-semibold uppercase tracking-wider text-[var(--poe-text-muted)]">
              Config Bundle (Share / Backup)
            </h3>
            <div className="flex flex-wrap gap-1.5">
              <button
                type="button"
                onClick={() => void handleExportBundle()}
                className="inline-flex items-center gap-1 rounded border border-[var(--poe-border)] px-2.5 py-1 text-[11px] text-[var(--poe-text)] hover:bg-[var(--poe-surface-subtle)]"
              >
                <Download className="h-3 w-3" />
                <span>Export Config Bundle</span>
              </button>
              <button
                type="button"
                onClick={handleCopyBundle}
                disabled={!bundleText}
                className="inline-flex items-center gap-1 rounded border border-[var(--poe-border)] px-2.5 py-1 text-[11px] text-[var(--poe-text)] hover:bg-[var(--poe-surface-subtle)] disabled:opacity-50"
              >
                <Copy className="h-3 w-3" />
                <span>Copy JSON</span>
              </button>
              <button
                type="button"
                onClick={() => void handleImportBundle()}
                disabled={!bundleText.trim()}
                className="inline-flex items-center gap-1 rounded border border-[var(--poe-border-strong)] bg-[var(--poe-accent)]/15 px-2.5 py-1 text-[11px] text-[var(--poe-accent-bright)] hover:bg-[var(--poe-accent)]/25 disabled:opacity-50"
              >
                <Upload className="h-3 w-3" />
                <span>Import Bundle</span>
              </button>
            </div>
            <textarea
              aria-label="Config bundle JSON"
              rows={5}
              value={bundleText}
              onChange={(e) => {
                setBundleText(e.target.value);
                if (bundleError) setBundleError(null);
              }}
              placeholder="Export or paste a poe2-overlay config bundle JSON..."
              className="w-full rounded border border-[var(--poe-border)] bg-black/25 p-2 font-mono text-[10px] text-[var(--poe-text)] focus:border-[var(--poe-border-strong)] focus:outline-none"
            />
            {bundleError ? (
              <p
                data-testid="bundle-import-error"
                className="text-[11px]"
                style={{ color: 'var(--poe-bad)' }}
              >
                {bundleError}
              </p>
            ) : null}
          </section>
        </div>
      </aside>
    </div>
  );
}
