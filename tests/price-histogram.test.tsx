import { act, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import * as ipc from '@/lib/ipc';
import { useOverlayStore } from '@/lib/store';
import { InstantPriceCard, PriceHistogram, RareFilterPanel } from '@/modules/price-check';
import type { ParsedItem, PriceCheckResult, PriceFilterSelection } from '@/types/contracts';

const SAMPLE_ITEM: ParsedItem = {
  rawText: 'Item Class: Rings\nRarity: Rare\nGale Coil\nRuby Ring',
  itemClass: 'Rings',
  rarity: 'rare',
  name: 'Gale Coil',
  baseType: 'Ruby Ring',
  itemLevel: 82,
  quality: null,
  stackSize: null,
  sockets: 0,
  corrupted: false,
  unidentified: false,
  advancedDataPresent: true,
  weaponStats: null,
  defenseStats: null,
  mods: [],
  affixSummary: null,
};

const SAMPLE_RESULT: PriceCheckResult = {
  source: 'trade2-live',
  league: 'Standard',
  queryId: 'q123',
  tradeUrl: 'https://www.pathofexile.com/trade2/search/poe2/Standard/q123',
  totalListings: 12,
  medianPrice: { currency: 'exalted', amount: 45 },
  minPrice: { currency: 'exalted', amount: 25 },
  p25Exalted: 35,
  p75Exalted: 60,
  listings: [
    {
      price: { currency: 'exalted', amount: 25 },
      exaltedEquivalent: 25,
      indexedAt: '2026-12-27T09:00:00Z',
      accountName: 'ExileOne',
      whisperAvailable: true,
    },
    {
      price: { currency: 'exalted', amount: 45 },
      exaltedEquivalent: 45,
      indexedAt: '2026-12-27T09:01:00Z',
      accountName: 'ExileTwo',
      whisperAvailable: true,
    },
  ],
  histogram: [
    { label: '25–40', minExalted: 25, maxExalted: 40, count: 4 },
    { label: '40–55', minExalted: 40, maxExalted: 55, count: 6 },
    { label: '55–70', minExalted: 55, maxExalted: 70, count: 2 },
  ],
  sparkline7d: [],
  change7dPct: null,
  liquidity: null,
  fetchedAt: '2026-12-27T09:00:00Z',
  isStale: false,
  rateLimitNote: null,
};

describe('Price check components: histogram, instant card, and rare filters', () => {
  beforeEach(() => {
    vi.restoreAllMocks();
    useOverlayStore.setState({
      rateLimit: null,
      toast: null,
    });
  });

  it('renders histogram bars and median/p25/p75 summary', () => {
    render(
      <PriceHistogram
        buckets={SAMPLE_RESULT.histogram}
        medianLabel="45.0 Ex"
        p25Exalted={35}
        p75Exalted={60}
      />,
    );

    expect(screen.getByTestId('price-histogram')).toBeInTheDocument();
    expect(screen.getAllByTestId('histogram-bar')).toHaveLength(3);
    expect(screen.getByText('Median: 45.0 Ex')).toBeInTheDocument();
    expect(screen.getByText(/35\.0–60\.0 Ex/)).toBeInTheDocument();
  });

  it('renders InstantPriceCard with stale badge and opens trade URL', () => {
    const openSpy = vi.spyOn(ipc, 'openExternalUrl').mockResolvedValue(undefined);

    render(
      <InstantPriceCard
        result={{
          ...SAMPLE_RESULT,
          source: 'aggregator-cache',
          isStale: true,
          sparkline7d: [40, 42, 45],
          change7dPct: 12.5,
          liquidity: 150,
        }}
      />,
    );

    expect(screen.getByTestId('instant-stale-badge')).toHaveTextContent('Stale');
    expect(screen.getByText('45.00 Ex')).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Open on Trade Site' }));
    expect(openSpy).toHaveBeenCalledWith(SAMPLE_RESULT.tradeUrl);
  });

  it('toggles rare filters, edits min value, searches on demand, and preserves results during rate limit', async () => {
    const searchSpy = vi.spyOn(ipc, 'searchTradeItem').mockResolvedValue(SAMPLE_RESULT);
    const initialFilters: PriceFilterSelection[] = [
      {
        statId: 'explicit.life',
        label: '+# to maximum Life',
        enabled: true,
        min: 78,
        max: null,
        kind: 'explicit',
      },
      {
        statId: 'explicit.fire_res',
        label: '+#% to Fire Resistance',
        enabled: false,
        min: 28,
        max: null,
        kind: 'explicit',
      },
    ];

    render(
      <RareFilterPanel item={SAMPLE_ITEM} league="Standard" initialFilters={initialFilters} />,
    );

    const fireCheckbox = screen.getByLabelText('+#% to Fire Resistance');
    fireEvent.click(fireCheckbox);

    const lifeMin = screen.getByLabelText('Min value for +# to maximum Life');
    fireEvent.change(lifeMin, { target: { value: '85' } });

    fireEvent.click(screen.getByRole('button', { name: 'Search Trade' }));

    await waitFor(() => {
      expect(searchSpy).toHaveBeenCalledWith(
        'Standard',
        SAMPLE_ITEM,
        expect.arrayContaining([
          expect.objectContaining({ statId: 'explicit.life', enabled: true, min: 85 }),
          expect.objectContaining({ statId: 'explicit.fire_res', enabled: true, min: 28 }),
        ]),
      );
      expect(screen.getByTestId('price-histogram')).toBeInTheDocument();
      expect(screen.getByText('ExileOne')).toBeInTheDocument();
    });

    // Simulate rate limit event: countdown displays while results remain visible.
    act(() => {
      useOverlayStore.setState({
        rateLimit: { bucket: 'trade-search', retryAfterMs: 5000, remaining: 0 },
      });
    });

    await waitFor(() => {
      expect(screen.getByTestId('rate-limit-banner')).toHaveTextContent(/Rate limited/);
      expect(screen.getByTestId('price-histogram')).toBeInTheDocument();
    });
  });
});
