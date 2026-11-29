import type { AssetSlotRole } from './asset-slot-role';

export interface AssetSlotInput {
  slot: AssetSlotRole;
  /** Drive node holding the referenced file. The owning space is resolved by the server. */
  driveNodeId: string;
  label?: string;
  sortOrder?: number;
}
