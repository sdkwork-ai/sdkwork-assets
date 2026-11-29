import type { AssetProfile } from './asset-profile';
import type { AssetSlotInput } from './asset-slot-input';
import type { AssetType } from './asset-type';
import type { MediaResource } from './media-resource';

export interface CreateAssetRequest {
  /** Existing Drive node to expose through /assets. */
  driveNodeId?: string;
  virtualReference?: { driveSpaceId?: string; title?: string; sourceDomain?: string; sourceResourceType?: string; sourceResourceId?: string; resourceSnapshot?: MediaResource; };
  title?: string;
  description?: string;
  scene?: string;
  source?: string;
  tags?: string[];
  assetType?: AssetType;
  profile?: AssetProfile;
  slots?: AssetSlotInput[];
}
