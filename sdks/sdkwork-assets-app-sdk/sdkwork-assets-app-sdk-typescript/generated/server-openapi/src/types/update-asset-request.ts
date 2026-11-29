import type { AssetProfile } from './asset-profile';
import type { AssetSlotInput } from './asset-slot-input';
import type { AssetType } from './asset-type';

export interface UpdateAssetRequest {
  title?: string;
  description?: string;
  scene?: string;
  source?: string;
  tags?: string[];
  visibility?: 'private' | 'organization' | 'public';
  assetType?: AssetType;
  profile?: AssetProfile;
  /** Replaces the whole slot set. An empty array clears every reference. */
  slots?: AssetSlotInput[];
}
