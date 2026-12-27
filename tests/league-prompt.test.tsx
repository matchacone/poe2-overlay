import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import * as ipc from '@/lib/ipc';
import { useOverlayStore } from '@/lib/store';
import { LeaguePromptModal, cloneDefaultLayouts } from '@/modules/overlay-shell';
import type { AppSettings } from '@/types/contracts';

const DEFAULT_SETTINGS: AppSettings = {
  league: null,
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

describe('LeaguePromptModal', () => {
  beforeEach(() => {
    vi.restoreAllMocks();
    useOverlayStore.setState({
      settings: { ...DEFAULT_SETTINGS },
      demoMode: true,
      leagues: [],
      currencyRates: [],
      leaguePromptDismissed: false,
      layouts: cloneDefaultLayouts(),
      toast: null,
    });
  });

  it('shows when league is null, reports hit-rect, and persists selected league', async () => {
    vi.spyOn(ipc, 'getLeagues').mockResolvedValue([
      { id: 'Conquerors of Wraeclast', text: 'Conquerors of Wraeclast', realm: 'poe2', isStale: false },
      { id: 'Standard', text: 'Standard', realm: 'poe2', isStale: false },
    ]);
    const updateSpy = vi.spyOn(ipc, 'updateSettings').mockImplementation(async (s) => s);
    vi.spyOn(ipc, 'getCurrencyRates').mockResolvedValue([]);

    render(<LeaguePromptModal />);

    const modal = screen.getByTestId('league-prompt-modal');
    expect(modal).toHaveAttribute('data-hit-rect', 'league-prompt-modal');

    const leagueBtn = await screen.findByRole('button', { name: 'Conquerors of Wraeclast' });
    fireEvent.click(leagueBtn);

    await waitFor(() => {
      expect(updateSpy).toHaveBeenCalledWith(
        expect.objectContaining({ league: 'Conquerors of Wraeclast' }),
      );
      expect(useOverlayStore.getState().settings?.league).toBe('Conquerors of Wraeclast');
      expect(screen.queryByTestId('league-prompt-modal')).not.toBeInTheDocument();
    });
  });

  it('shows offline fallback banner and allows skipping in Demo Mode', async () => {
    vi.spyOn(ipc, 'getLeagues').mockResolvedValue([
      { id: 'Standard', text: 'Standard', realm: 'poe2', isStale: true },
    ]);

    render(<LeaguePromptModal />);

    expect(await screen.findByText(/Offline or unreachable/)).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Skip for now (Demo Mode)' }));
    expect(screen.queryByTestId('league-prompt-modal')).not.toBeInTheDocument();
  });

  it('does not render when league is already configured', () => {
    useOverlayStore.setState({
      settings: { ...DEFAULT_SETTINGS, league: 'Standard' },
    });

    render(<LeaguePromptModal />);
    expect(screen.queryByTestId('league-prompt-modal')).not.toBeInTheDocument();
  });
});
