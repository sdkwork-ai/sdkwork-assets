import type { AssetSlotRole } from './asset-slot-role';

export interface AssetSlotRef {
  slot: AssetSlotRole;
  driveSpaceId: string;
  driveNodeId: string;
  driveUri: string;
  label?: string;
  sortOrder?: number;
}
