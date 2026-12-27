import { fireEvent, render, screen } from '@testing-library/react';
import { beforeEach, describe, expect, it } from 'vitest';
import { App } from '@/App';
import { useOverlayStore } from '@/lib/store';
import { DEFAULT_THEME_ID, cloneDefaultLayouts } from '@/modules/overlay-shell';
import type { ParsedItem } from '@/types/contracts';

const ADVANCED_RING: ParsedItem = {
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
  mods: [
    {
      rawText: '+92(80-99) to maximum Life',
      normalizedTemplate: '+# to maximum Life',
      values: [92],
      kind: 'explicit',
      isPrefix: true,
      tier: 1,
      modFamily: 'Life',
      tags: ['Life'],
    },
    {
      rawText: '+23(20-27)% to Chaos Resistance (desecrated)',
      normalizedTemplate: '+#% to Chaos Resistance',
      values: [23],
      kind: 'desecrated',
      isPrefix: false,
      tier: 1,
      modFamily: 'ChaosResistance',
      tags: ['Chaos', 'Resistance'],
    },
  ],
  affixSummary: {
    prefixesUsed: 2,
    prefixesMax: 3,
    suffixesUsed: 3,
    suffixesMax: 3,
    isEstimated: false,
  },
};

const PLAIN_CROSSBOW: ParsedItem = {
  rawText: 'Item Class: Crossbows\nRarity: Rare\nBlight Volley\nDyad Crossbow',
  itemClass: 'Crossbows',
  rarity: 'rare',
  name: 'Blight Volley',
  baseType: 'Dyad Crossbow',
  itemLevel: 82,
  quality: 20,
  stackSize: null,
  sockets: 2,
  corrupted: false,
  unidentified: false,
  advancedDataPresent: false,
  weaponStats: {
    physicalDps: 196.35,
    elementalDps: 125.4,
    chaosDps: 31.35,
    totalDps: 353.1,
    critChance: 6.2,
    attacksPerSecond: 1.65,
  },
  defenseStats: null,
  mods: [
    {
      rawText: '+118% increased Physical Damage',
      normalizedTemplate: '+#% increased Physical Damage',
      values: [118],
      kind: 'explicit',
      isPrefix: true,
      tier: null,
      modFamily: 'PhysicalDamage',
      tags: [],
    },
  ],
  affixSummary: {
    prefixesUsed: 2,
    prefixesMax: 3,
    suffixesUsed: 2,
    suffixesMax: 3,
    isEstimated: true,
  },
};

describe('Item parser UI: inspector, fixture selector, and toast', () => {
  beforeEach(() => {
    useOverlayStore.setState({
      health: null,
      windowState: null,
      settings: null,
      layouts: cloneDefaultLayouts(),
      demoMode: true,
      activeThemeId: DEFAULT_THEME_ID,
      demoBackdrop: 'transparent',
      simulatedState: 'idle',
      demoFixtures: [],
      lastParsedItem: null,
      toast: null,
    });
  });

  it('renders parsed advanced ring with tier badges and collapsible JSON inspector', () => {
    useOverlayStore.setState({
      simulatedState: 'price-check',
      lastParsedItem: ADVANCED_RING,
    });

    render(<App />);

    expect(screen.getByText('Gale Coil — Ruby Ring')).toBeInTheDocument();
    expect(screen.getAllByText('+# to maximum Life').length).toBeGreaterThanOrEqual(1);
    expect(screen.getByText('P1')).toBeInTheDocument();
    expect(screen.getByText('S1')).toBeInTheDocument();
    expect(screen.getByText(/2\/3 Prefixes • 3\/3 Suffixes \(advanced\)/)).toBeInTheDocument();

    expect(screen.queryByTestId('parsed-item-json')).not.toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Show Parsed JSON' }));
    expect(screen.getByTestId('parsed-item-json')).toHaveTextContent('"baseType": "Ruby Ring"');
  });

  it('renders weapon DPS and estimated badge for plain Ctrl+C crossbow', () => {
    useOverlayStore.setState({
      simulatedState: 'gear-compare',
      lastParsedItem: PLAIN_CROSSBOW,
    });

    render(<App />);

    expect(screen.getByText('Blight Volley — Dyad Crossbow')).toBeInTheDocument();
    expect(screen.getAllByText('353.1').length).toBeGreaterThanOrEqual(1);
    expect(screen.getByText(/\(estimated\)/)).toBeInTheDocument();
  });

  it('renders fixture injector controls and non-blocking toast pill', () => {
    useOverlayStore.setState({
      demoFixtures: [
        {
          id: 'rare_ring_advanced',
          label: 'Gale Coil (Ctrl+Alt+C)',
          category: 'Rare',
          rawText: 'Item Class: Rings',
        },
      ],
      toast: {
        level: 'info',
        message: 'No Path of Exile 2 item under cursor.',
      },
    });

    render(<App />);

    expect(screen.getByLabelText('Demo item fixture')).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Inject' })).toBeInTheDocument();
    expect(screen.getByTestId('overlay-toast')).toHaveTextContent(
      'No Path of Exile 2 item under cursor.',
    );
  });
});
