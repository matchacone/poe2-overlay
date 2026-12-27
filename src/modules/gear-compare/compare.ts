import type {
  AffixSlotSummary,
  EquipmentSlot,
  GearDiffResult,
  ParsedItem,
  StatDelta,
  StatWeightProfile,
} from '@/types/contracts';

const SIDEGRADE_THRESHOLD = 5.0;
const PROFILE_ID_RE = /^[a-z0-9_-]+$/;

export const EQUIPMENT_SLOTS: ReadonlyArray<{ id: EquipmentSlot; label: string }> = [
  { id: 'weapon_main', label: 'Main Hand' },
  { id: 'weapon_off', label: 'Off Hand' },
  { id: 'helm', label: 'Helmet' },
  { id: 'body', label: 'Body Armour' },
  { id: 'gloves', label: 'Gloves' },
  { id: 'boots', label: 'Boots' },
  { id: 'belt', label: 'Belt' },
  { id: 'amulet', label: 'Amulet' },
  { id: 'ring_1', label: 'Ring 1' },
  { id: 'ring_2', label: 'Ring 2' },
];

export const EDITABLE_WEIGHT_KEYS: ReadonlyArray<{ key: string; label: string }> = [
  { key: 'weapon_total_dps', label: 'Weapon DPS' },
  { key: 'max_life', label: 'Max Life' },
  { key: 'fire_res', label: 'Fire Res' },
  { key: 'cold_res', label: 'Cold Res' },
  { key: 'lightning_res', label: 'Lightning Res' },
  { key: 'chaos_res', label: 'Chaos Res' },
  { key: 'movement_speed', label: 'Move Speed' },
  { key: 'energy_shield', label: 'Energy Shield' },
];

const STAT_LABELS: Record<string, string> = {
  weapon_total_dps: 'Weapon Total DPS',
  weapon_phys_dps: 'Physical DPS',
  weapon_ele_dps: 'Elemental DPS',
  max_life: 'Maximum Life',
  max_mana: 'Maximum Mana',
  fire_res: 'Fire Resistance',
  cold_res: 'Cold Resistance',
  lightning_res: 'Lightning Resistance',
  chaos_res: 'Chaos Resistance',
  movement_speed: 'Movement Speed',
  attack_speed: 'Attack Speed',
  crit_damage: 'Critical Damage Bonus',
  energy_shield: 'Energy Shield',
  armour: 'Armour',
  evasion: 'Evasion',
  block_chance: 'Block Chance',
  spirit: 'Spirit',
  strength: 'Strength',
  dexterity: 'Dexterity',
  intelligence: 'Intelligence',
  item_rarity: 'Item Rarity',
  open_prefixes: 'Open Prefixes',
  open_suffixes: 'Open Suffixes',
};

function round2(value: number): number {
  return Math.round(value * 100) / 100;
}

export function inferSlotFromItemClass(itemClass: string): EquipmentSlot {
  const lower = itemClass.toLowerCase();
  if (
    lower.includes('shield') ||
    lower.includes('quiver') ||
    lower.includes('focus') ||
    lower.includes('buckler')
  ) {
    return 'weapon_off';
  }
  if (lower.includes('helmet') || lower.includes('helm')) return 'helm';
  if (lower.includes('body armour')) return 'body';
  if (lower.includes('glove')) return 'gloves';
  if (lower.includes('boot')) return 'boots';
  if (lower.includes('belt')) return 'belt';
  if (lower.includes('amulet')) return 'amulet';
  if (lower.includes('ring')) return 'ring_1';
  return 'weapon_main';
}

function addStat(map: Map<string, number>, key: string, value: number): void {
  if (!Number.isFinite(value) || value === 0) return;
  map.set(key, (map.get(key) ?? 0) + value);
}

export function extractClientItemStats(item: ParsedItem): Map<string, number> {
  const stats = new Map<string, number>();

  if (item.weaponStats) {
    addStat(stats, 'weapon_total_dps', item.weaponStats.totalDps);
    addStat(stats, 'weapon_phys_dps', item.weaponStats.physicalDps);
    addStat(stats, 'weapon_ele_dps', item.weaponStats.elementalDps);
  }
  if (item.defenseStats) {
    if (item.defenseStats.armour !== null) addStat(stats, 'armour', item.defenseStats.armour);
    if (item.defenseStats.evasion !== null) addStat(stats, 'evasion', item.defenseStats.evasion);
    if (item.defenseStats.energyShield !== null) {
      addStat(stats, 'energy_shield', item.defenseStats.energyShield);
    }
    if (item.defenseStats.blockChance !== null) {
      addStat(stats, 'block_chance', item.defenseStats.blockChance);
    }
    if (item.defenseStats.spirit !== null) addStat(stats, 'spirit', item.defenseStats.spirit);
  }

  for (const mod of item.mods) {
    if (
      mod.kind !== 'explicit' &&
      mod.kind !== 'implicit' &&
      mod.kind !== 'desecrated' &&
      mod.kind !== 'rune' &&
      mod.kind !== 'enchant'
    ) {
      continue;
    }
    const val = mod.values[0];
    if (val === undefined) continue;
    const lower = mod.normalizedTemplate.toLowerCase();

    if (lower.includes('all elemental resistances')) {
      addStat(stats, 'fire_res', val);
      addStat(stats, 'cold_res', val);
      addStat(stats, 'lightning_res', val);
    } else if (lower.includes('fire resistance')) addStat(stats, 'fire_res', val);
    else if (lower.includes('cold resistance')) addStat(stats, 'cold_res', val);
    else if (lower.includes('lightning resistance')) addStat(stats, 'lightning_res', val);
    else if (lower.includes('chaos resistance')) addStat(stats, 'chaos_res', val);
    else if (lower.includes('maximum life')) addStat(stats, 'max_life', val);
    else if (lower.includes('maximum mana')) addStat(stats, 'max_mana', val);
    else if (lower.includes('movement speed')) addStat(stats, 'movement_speed', val);
    else if (lower.includes('attack speed')) addStat(stats, 'attack_speed', val);
    else if (lower.includes('critical damage')) addStat(stats, 'crit_damage', val);
    else if (lower.includes('to all attributes')) {
      addStat(stats, 'strength', val);
      addStat(stats, 'dexterity', val);
      addStat(stats, 'intelligence', val);
    } else if (lower.includes('to strength')) addStat(stats, 'strength', val);
    else if (lower.includes('to dexterity')) addStat(stats, 'dexterity', val);
    else if (lower.includes('to intelligence')) addStat(stats, 'intelligence', val);
    else if (lower.includes('to spirit')) addStat(stats, 'spirit', val);
    else if (lower.includes('rarity of items')) addStat(stats, 'item_rarity', val);
    else if (lower.includes('maximum energy shield')) addStat(stats, 'energy_shield', val);
  }

  return stats;
}

function openSlots(summary: AffixSlotSummary | null): [number, number] {
  if (!summary) return [0, 0];
  return [
    Math.max(0, summary.prefixesMax - summary.prefixesUsed),
    Math.max(0, summary.suffixesMax - summary.suffixesUsed),
  ];
}

export function computeClientGearDiff(
  slot: EquipmentSlot,
  equipped: ParsedItem | null,
  candidate: ParsedItem,
  profile: StatWeightProfile,
): GearDiffResult {
  const eqStats = equipped ? extractClientItemStats(equipped) : new Map<string, number>();
  const candStats = extractClientItemStats(candidate);
  const allKeys = Array.from(new Set([...eqStats.keys(), ...candStats.keys()])).sort();

  const statDeltas: StatDelta[] = [];
  let eqScore = 0;
  let candScore = 0;

  for (const key of allKeys) {
    const eqVal = eqStats.get(key) ?? 0;
    const candVal = candStats.get(key) ?? 0;
    const delta = candVal - eqVal;
    const weight = profile.weights[key] ?? 0;
    eqScore += eqVal * weight;
    candScore += candVal * weight;

    if (Math.abs(delta) > 1e-6 || (weight !== 0 && (eqVal !== 0 || candVal !== 0))) {
      statDeltas.push({
        statKey: key,
        label: STAT_LABELS[key] ?? key.replaceAll('_', ' '),
        equippedValue: round2(eqVal),
        candidateValue: round2(candVal),
        delta: round2(delta),
        weightedScoreDelta: round2(delta * weight),
      });
    }
  }

  const [eqOpenP, eqOpenS] = openSlots(equipped?.affixSummary ?? null);
  const [candOpenP, candOpenS] = openSlots(candidate.affixSummary);

  eqScore += eqOpenP * profile.openPrefixValue + eqOpenS * profile.openSuffixValue;
  candScore += candOpenP * profile.openPrefixValue + candOpenS * profile.openSuffixValue;

  if (Math.abs(candOpenP - eqOpenP) > 1e-6 && profile.openPrefixValue !== 0) {
    const delta = candOpenP - eqOpenP;
    statDeltas.push({
      statKey: 'open_prefixes',
      label: STAT_LABELS.open_prefixes,
      equippedValue: eqOpenP,
      candidateValue: candOpenP,
      delta,
      weightedScoreDelta: round2(delta * profile.openPrefixValue),
    });
  }
  if (Math.abs(candOpenS - eqOpenS) > 1e-6 && profile.openSuffixValue !== 0) {
    const delta = candOpenS - eqOpenS;
    statDeltas.push({
      statKey: 'open_suffixes',
      label: STAT_LABELS.open_suffixes,
      equippedValue: eqOpenS,
      candidateValue: candOpenS,
      delta,
      weightedScoreDelta: round2(delta * profile.openSuffixValue),
    });
  }

  statDeltas.sort((a, b) => Math.abs(b.weightedScoreDelta) - Math.abs(a.weightedScoreDelta));

  const totalDeltaScore = round2(candScore - eqScore);
  const verdict: GearDiffResult['verdict'] =
    totalDeltaScore > SIDEGRADE_THRESHOLD
      ? 'upgrade'
      : totalDeltaScore < -SIDEGRADE_THRESHOLD
        ? 'downgrade'
        : 'sidegrade';

  return {
    slot,
    profileId: profile.id,
    equippedScore: round2(eqScore),
    candidateScore: round2(candScore),
    totalDeltaScore,
    verdict,
    statDeltas,
    affixComparison: {
      equipped: equipped?.affixSummary ?? null,
      candidate: candidate.affixSummary,
    },
  };
}

export function validateProfileJson(raw: string): { profile?: StatWeightProfile; error?: string } {
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return { error: 'Invalid JSON syntax.' };
  }

  if (typeof parsed !== 'object' || parsed === null || Array.isArray(parsed)) {
    return { error: 'Profile must be a JSON object.' };
  }

  const rec = parsed as Record<string, unknown>;
  if (typeof rec.id !== 'string' || !PROFILE_ID_RE.test(rec.id.trim().toLowerCase())) {
    return { error: 'Profile "id" must be kebab-case (a-z, 0-9, -, _).' };
  }
  if (typeof rec.name !== 'string' || rec.name.trim().length === 0) {
    return { error: 'Profile "name" cannot be empty.' };
  }
  if (typeof rec.version !== 'number' || !Number.isInteger(rec.version) || rec.version < 1) {
    return { error: 'Profile "version" must be a positive integer.' };
  }
  if (
    typeof rec.openPrefixValue !== 'number' ||
    !Number.isFinite(rec.openPrefixValue) ||
    typeof rec.openSuffixValue !== 'number' ||
    !Number.isFinite(rec.openSuffixValue)
  ) {
    return { error: '"openPrefixValue" and "openSuffixValue" must be finite numbers.' };
  }
  if (typeof rec.weights !== 'object' || rec.weights === null || Array.isArray(rec.weights)) {
    return { error: 'Profile "weights" must be an object of stat keys to numbers.' };
  }

  const weights: Record<string, number> = {};
  for (const [k, v] of Object.entries(rec.weights as Record<string, unknown>)) {
    if (typeof v !== 'number' || !Number.isFinite(v)) {
      return { error: `Weight for "${k}" must be a finite number.` };
    }
    weights[k] = v;
  }

  return {
    profile: {
      id: rec.id.trim().toLowerCase(),
      name: rec.name.trim(),
      description: typeof rec.description === 'string' ? rec.description.trim() : '',
      version: rec.version,
      weights,
      openPrefixValue: rec.openPrefixValue,
      openSuffixValue: rec.openSuffixValue,
    },
  };
}
