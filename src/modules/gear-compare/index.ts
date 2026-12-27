export const GEAR_COMPARE_MODULE_ID = 'gear-compare' as const;

export { GearComparePopup } from './GearComparePopup';
export { VerdictBadge } from './VerdictBadge';
export {
  EDITABLE_WEIGHT_KEYS,
  EQUIPMENT_SLOTS,
  computeClientGearDiff,
  extractClientItemStats,
  inferSlotFromItemClass,
  validateProfileJson,
} from './compare';
