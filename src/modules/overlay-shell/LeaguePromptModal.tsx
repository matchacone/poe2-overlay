import { useCallback, useEffect, useState } from 'react';
import { Globe, RefreshCw, WifiOff } from 'lucide-react';
import { getCurrencyRates, getLeagues, setOverlayInteractive, updateSettings } from '@/lib/ipc';
import { useOverlayStore } from '@/lib/store';

export function LeaguePromptModal() {
  const settings = useOverlayStore((s) => s.settings);
  const demoMode = useOverlayStore((s) => s.demoMode);
  const leagues = useOverlayStore((s) => s.leagues);
  const dismissed = useOverlayStore((s) => s.leaguePromptDismissed);
  const setLeagues = useOverlayStore((s) => s.setLeagues);
  const setSettings = useOverlayStore((s) => s.setSettings);
  const setCurrencyRates = useOverlayStore((s) => s.setCurrencyRates);
  const setDismissed = useOverlayStore((s) => s.setLeaguePromptDismissed);
  const setToast = useOverlayStore((s) => s.setToast);

  const [loading, setLoading] = useState(false);
  const [savingId, setSavingId] = useState<string | null>(null);

  const shouldShow = settings !== null && settings.league === null && !dismissed;

  const fetchLeagues = useCallback(
    async (forceRefresh = false) => {
      setLoading(true);
      try {
        const result = await getLeagues(forceRefresh);
        setLeagues(result);
      } catch {
        setToast({
          level: 'warn',
          message: 'Unable to fetch PoE 2 leagues; showing offline fallback options.',
        });
      } finally {
        setLoading(false);
      }
    },
    [setLeagues, setToast],
  );

  useEffect(() => {
    if (!shouldShow) {
      return;
    }
    void setOverlayInteractive(true, false);
    if (leagues.length === 0) {
      void fetchLeagues(false);
    }
  }, [fetchLeagues, leagues.length, shouldShow]);

  if (!shouldShow || !settings) {
    return null;
  }

  const isOffline = leagues.length > 0 && leagues.every((l) => l.isStale);

  const handleSelectLeague = async (leagueId: string) => {
    setSavingId(leagueId);
    const updated = { ...settings, league: leagueId };
    try {
      const persisted = (await updateSettings(updated)) ?? updated;
      setSettings(persisted);
      setDismissed(true);
      void setOverlayInteractive(false, true);
      void getCurrencyRates(leagueId, false)
        .then((rates) => {
          if (rates.length > 0) {
            setCurrencyRates(rates);
          }
        })
        .catch(() => {
          // Non-blocking preload; converter popup handles retry.
        });
    } catch (err: unknown) {
      setToast({
        level: 'warn',
        message: err instanceof Error ? err.message : 'Failed to save league selection.',
      });
    } finally {
      setSavingId(null);
    }
  };

  const handleSkip = () => {
    setDismissed(true);
    void setOverlayInteractive(false, true);
  };

  return (
    <div
      className="pointer-events-auto fixed inset-0 z-40 flex items-center justify-center bg-black/50 p-4"
      data-testid="league-prompt-backdrop"
    >
      <section
        role="dialog"
        aria-modal="true"
        aria-labelledby="league-prompt-title"
        data-testid="league-prompt-modal"
        data-hit-rect="league-prompt-modal"
        className="poe-panel poe-panel-elevated w-full max-w-sm p-5 text-xs"
      >
        <header className="mb-3 flex items-start justify-between gap-2 border-b border-[var(--poe-border)] pb-2.5">
          <div className="flex items-center gap-2">
            <Globe className="h-4 w-4 text-[var(--poe-accent)]" />
            <div>
              <h2
                id="league-prompt-title"
                className="poe-heading text-sm font-semibold text-[var(--poe-accent-bright)]"
              >
                Select PoE 2 League
              </h2>
              <p className="text-[11px] text-[var(--poe-text-muted)]">
                Used for currency rates and price checks. Change anytime in Settings.
              </p>
            </div>
          </div>
          <button
            type="button"
            onClick={() => void fetchLeagues(true)}
            disabled={loading}
            aria-label="Retry loading leagues"
            className="rounded border border-[var(--poe-border)] p-1 text-[var(--poe-text-muted)] transition-colors hover:bg-[var(--poe-surface-subtle)] hover:text-[var(--poe-text)] disabled:opacity-50"
          >
            <RefreshCw className={`h-3.5 w-3.5 ${loading ? 'animate-spin' : ''}`} />
          </button>
        </header>

        {isOffline ? (
          <div
            className="mb-3 flex items-center gap-2 rounded border px-2.5 py-1.5 text-[11px]"
            style={{
              borderColor: 'color-mix(in srgb, var(--poe-warn) 45%, transparent)',
              backgroundColor: 'color-mix(in srgb, var(--poe-warn) 12%, transparent)',
              color: 'var(--poe-warn)',
            }}
          >
            <WifiOff className="h-3.5 w-3.5 shrink-0" />
            <span>Offline or unreachable — showing fallback leagues.</span>
          </div>
        ) : null}

        <div className="space-y-1.5">
          {loading && leagues.length === 0 ? (
            <p className="py-4 text-center text-[var(--poe-text-muted)]">Loading leagues...</p>
          ) : (
            leagues.map((league) => (
              <button
                key={league.id}
                type="button"
                disabled={savingId !== null}
                onClick={() => void handleSelectLeague(league.id)}
                className="flex w-full items-center justify-between rounded border border-[var(--poe-border)] bg-[var(--poe-surface-subtle)] px-3 py-2 text-left text-xs text-[var(--poe-text)] transition-colors hover:border-[var(--poe-border-strong)] hover:text-[var(--poe-accent-bright)] disabled:opacity-50"
              >
                <span className="font-medium">{league.text || league.id}</span>
                {savingId === league.id ? (
                  <span className="text-[10px] text-[var(--poe-text-muted)]">Saving...</span>
                ) : league.isStale ? (
                  <span className="text-[10px] text-[var(--poe-warn)]">Fallback</span>
                ) : null}
              </button>
            ))
          )}
        </div>

        <footer className="mt-4 flex items-center justify-between border-t border-[var(--poe-border)] pt-2.5">
          <button
            type="button"
            onClick={() => void fetchLeagues(true)}
            disabled={loading}
            className="text-[11px] text-[var(--poe-text-muted)] underline-offset-2 hover:text-[var(--poe-text)] hover:underline"
          >
            Retry
          </button>
          {demoMode ? (
            <button
              type="button"
              onClick={handleSkip}
              className="rounded border border-[var(--poe-border)] px-2.5 py-1 text-[11px] text-[var(--poe-text-muted)] transition-colors hover:bg-[var(--poe-surface-subtle)] hover:text-[var(--poe-text)]"
            >
              Skip for now (Demo Mode)
            </button>
          ) : null}
        </footer>
      </section>
    </div>
  );
}
