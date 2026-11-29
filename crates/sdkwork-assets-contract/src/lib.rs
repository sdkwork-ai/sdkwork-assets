//! Canonical contracts for SDKWork unified asset management.
//!
//! Authority: `ASSET_SPEC.md`, `MEDIA_RESOURCE_SPEC.md`, `DRIVE_SPEC.md`.
//! Storage lifecycle remains owned by `sdkwork-drive`; global asset catalog HTTP
//! authority lives in `sdkwork-assets` (`/app/v3/api/assets*`).

mod artifact;
mod asset_type;
mod media_kind;
mod media_resource;
mod provenance;

pub use artifact::{
    AssetCatalogRef, AssetLifecycleState, AssetSourceType, ImportedMediaArtifact, MediaArtifact,
    MediaArtifactBatch,
};
pub use asset_type::{
    validate_asset_profile, validate_asset_slots, AssetContractError, AssetSlotInput,
    AssetSlotRole, AssetType, StoredAssetSlot, ASSET_PROFILE_MAX_BYTES,
    ASSET_PROFILE_PROPERTY_KEY, ASSET_SLOTS_MAX, ASSET_SLOTS_PROPERTY_KEY,
    ASSET_SLOT_LABEL_MAX_CHARS, ASSET_TYPE_PROPERTY_KEY, DEFAULT_ASSET_TYPE,
};
pub use media_kind::{MediaKind, MediaSource};
pub use media_resource::{
    media_kind_to_asset_kind, MediaAccess, MediaAccessVisibility, MediaAiProvenance,
    MediaAiProvenanceKind, MediaChecksum, MediaModerationStatus, MediaResource, MediaResourceError,
};
pub use provenance::{GenerationProvenance, ProviderRef};
