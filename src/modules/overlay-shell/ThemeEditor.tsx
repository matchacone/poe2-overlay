import { useState } from 'react';
import { Palette, RotateCcw, Upload } from 'lucide-react';
import { importThemeJson, isTauriRuntime, updateSettings } from '@/lib/ipc';
import { useOverlayStore } from '@/lib/store';
import { BUILTIN_THEMES, validateThemePack } from './themes';

export function ThemeEditor() {
  const settings = useOverlayStore((s) => s.settings);
  const activeThemeId = useOverlayStore((s) => s.activeThemeId);
  const customThemes = useOverlayStore((s) => s.customThemes);
  const customCss = useOverlayStore((s) => s.customCss);
  const setActiveThemeId = useOverlayStore((s) => s.setActiveThemeId);
  const setCustomThemes = useOverlayStore((s) => s.setCustomThemes);
  const setCustomCss = useOverlayStore((s) => s.setCustomCss);
  const setSettings = useOverlayStore((s) => s.setSettings);

  const [themeJson, setThemeJson] = useState('');
  const [themeError, setThemeError] = useState<string | null>(null);

  const allThemes = [...BUILTIN_THEMES, ...customThemes];

  const handleSelectTheme = (themeId: string) => {
    setActiveThemeId(themeId);
    if (settings) {
      const updated = { ...settings, activeThemeId: themeId };
      setSettings(updated);
      void updateSettings(updated);
    }
  };

  const handleCustomCssChange = (nextCss: string) => {
    setCustomCss(nextCss);
    if (settings) {
      const updated = { ...settings, customCss: nextCss };
      setSettings(updated);
      void updateSettings(updated);
    }
  };

  const handleResetCustomCss = () => {
    handleCustomCssChange('');
  };

  const handleImportTheme = () => {
    setThemeError(null);
    let parsedRaw: unknown;
    try {
      parsedRaw = JSON.parse(themeJson);
    } catch {
      setThemeError('Invalid theme JSON syntax.');
      return;
    }

    try {
      const validated = validateThemePack(parsedRaw);
      const next = customThemes.some((t) => t.id === validated.id)
        ? customThemes.map((t) => (t.id === validated.id ? validated : t))
        : [...customThemes, validated];
      setCustomThemes(next);
      setActiveThemeId(validated.id);
      setThemeJson('');

      if (settings) {
        const updated = { ...settings, activeThemeId: validated.id };
        setSettings(updated);
        void updateSettings(updated);
      }

      if (isTauriRuntime()) {
        void importThemeJson(JSON.stringify(validated)).catch((err: unknown) => {
          setThemeError(err instanceof Error ? err.message : 'Failed to save theme.');
        });
      }
    } catch (err: unknown) {
      setThemeError(err instanceof Error ? err.message : 'Invalid theme pack.');
    }
  };

  return (
    <div className="space-y-3">
      <div>
        <div className="mb-1.5 flex items-center gap-1.5 text-[11px] font-medium text-[var(--poe-accent-bright)]">
          <Palette className="h-3.5 w-3.5" />
          <span>Theme Preset</span>
        </div>
        <div className="grid grid-cols-2 gap-1.5">
          {allThemes.map((theme) => {
            const active = activeThemeId === theme.id;
            return (
              <button
                key={theme.id}
                type="button"
                aria-pressed={active}
                onClick={() => handleSelectTheme(theme.id)}
                className={`rounded border px-2 py-1.5 text-left text-[11px] transition-colors ${
                  active
                    ? 'border-[var(--poe-border-strong)] bg-[var(--poe-accent)]/20 text-[var(--poe-accent-bright)]'
                    : 'border-[var(--poe-border)] bg-[var(--poe-surface-subtle)] text-[var(--poe-text)] hover:border-[var(--poe-border-strong)]'
                }`}
              >
                <div className="truncate font-medium">{theme.name}</div>
                <div className="truncate text-[9px] text-[var(--poe-text-muted)]">{theme.id}</div>
              </button>
            );
          })}
        </div>
      </div>

      <div className="space-y-1.5">
        <div className="flex items-center justify-between">
          <label
            htmlFor="custom-css-input"
            className="text-[11px] font-medium text-[var(--poe-text)]"
          >
            Custom CSS Overrides
          </label>
          <button
            type="button"
            onClick={handleResetCustomCss}
            className="inline-flex items-center gap-1 rounded border border-[var(--poe-border)] px-2 py-0.5 text-[10px] text-[var(--poe-text-muted)] hover:bg-[var(--poe-surface-subtle)] hover:text-[var(--poe-text)]"
          >
            <RotateCcw className="h-3 w-3" />
            <span>Reset Custom CSS</span>
          </button>
        </div>
        <textarea
          id="custom-css-input"
          aria-label="Custom CSS Overrides"
          rows={3}
          value={customCss}
          onChange={(e) => handleCustomCssChange(e.target.value)}
          placeholder=".poe-panel { backdrop-filter: none; }"
          className="w-full rounded border border-[var(--poe-border)] bg-black/25 p-2 font-mono text-[10px] text-[var(--poe-text)] focus:border-[var(--poe-border-strong)] focus:outline-none"
        />
      </div>

      <div className="space-y-1.5">
        <label
          htmlFor="theme-json-input"
          className="block text-[10px] uppercase tracking-wider text-[var(--poe-text-muted)]"
        >
          Import Theme Pack JSON
        </label>
        <textarea
          id="theme-json-input"
          aria-label="Theme pack JSON input"
          rows={2}
          value={themeJson}
          onChange={(e) => {
            setThemeJson(e.target.value);
            if (themeError) setThemeError(null);
          }}
          placeholder='{"id":"my-theme","name":"My Theme","description":"","version":1,"tokens":{...}}'
          className="w-full rounded border border-[var(--poe-border)] bg-black/25 p-2 font-mono text-[10px] text-[var(--poe-text)] focus:border-[var(--poe-border-strong)] focus:outline-none"
        />
        {themeError ? (
          <p className="text-[11px]" style={{ color: 'var(--poe-bad)' }}>
            {themeError}
          </p>
        ) : null}
        <button
          type="button"
          onClick={handleImportTheme}
          className="inline-flex items-center gap-1 rounded border border-[var(--poe-border)] px-2.5 py-1 text-[11px] text-[var(--poe-text)] hover:bg-[var(--poe-surface-subtle)]"
        >
          <Upload className="h-3 w-3" />
          <span>Import Theme JSON</span>
        </button>
      </div>
    </div>
  );
}
