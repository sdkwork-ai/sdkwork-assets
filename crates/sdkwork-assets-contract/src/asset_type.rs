//! Unified asset taxonomy: asset types, slot roles, and profile guards.
//!
//! Authority: `ASSET_SPEC.md`.
//!
//! The global asset catalog in `sdkwork-drive` stores one node per asset and
//! keeps business metadata in `dr_drive_node_property`. Three properties carry
//! the unified-asset dimension:
//!
//! - [`ASSET_TYPE_PROPERTY_KEY`]: which library the asset belongs to.
//! - [`ASSET_PROFILE_PROPERTY_KEY`]: the type profile as a JSON object.
//! - [`ASSET_SLOTS_PROPERTY_KEY`]: the ordered reference set (face image,
//!   three-view sheet, costume, voice sample, ...).
//!
//! `assetType` is the business-library discriminator and stays orthogonal to
//! `assetKind`, which derives from the file's content type. Profiles and slots
//! are extensible metadata validated here so every surface enforces one
//! contract.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

/// Node property key holding the asset type of a catalog asset.
pub const ASSET_TYPE_PROPERTY_KEY: &str = "global.asset.type";
/// Node property key holding the JSON object profile of a catalog asset.
pub const ASSET_PROFILE_PROPERTY_KEY: &str = "global.asset.profile";
/// Node property key holding the JSON array of asset slot references.
pub const ASSET_SLOTS_PROPERTY_KEY: &str = "global.asset.slots";

/// Default asset type reported when a catalog node carries no type property.
pub const DEFAULT_ASSET_TYPE: &str = "media";

/// Maximum accepted size of one serialized asset profile, in bytes.
pub const ASSET_PROFILE_MAX_BYTES: usize = 16 * 1024;
/// Maximum number of slot references carried by one asset.
pub const ASSET_SLOTS_MAX: usize = 32;
/// Maximum accepted length of a slot label, in Unicode scalar values.
pub const ASSET_SLOT_LABEL_MAX_CHARS: usize = 64;

/// Rejects malformed asset type, slot, or profile input.
#[derive(Clone, Debug, Error, Eq, PartialEq)]
pub enum AssetContractError {
    /// The value is not one of the canonical asset types.
    #[error("asset type is invalid: {0}")]
    InvalidAssetType(String),
    /// The value is not one of the canonical slot roles.
    #[error("asset slot role is invalid: {0}")]
    InvalidSlotRole(String),
    /// The slot role is canonical but not valid for the asset type.
    #[error("asset slot role '{slot}' is not allowed for asset type '{asset_type}'")]
    SlotRoleNotAllowedForType {
        /// Canonical slot role name.
        slot: &'static str,
        /// Canonical asset type name.
        asset_type: &'static str,
    },
    /// The asset carries more slot references than the contract allows.
    #[error("asset carries {actual} slot references; the maximum is {max}")]
    TooManySlots {
        /// Number of slot references supplied by the caller.
        actual: usize,
        /// Contract maximum.
        max: usize,
    },
    /// A slot reference names no drive node.
    #[error("asset slot role '{0}' requires a drive node id")]
    SlotNodeMissing(String),
    /// The same drive node is referenced twice in one slot set.
    #[error("asset slot references drive node '{0}' more than once")]
    DuplicateSlotNode(String),
    /// A slot label exceeds the contract length.
    #[error("asset slot label exceeds {max} characters")]
    SlotLabelTooLong {
        /// Contract maximum.
        max: usize,
    },
    /// The profile is not a JSON object.
    #[error("asset profile must be a JSON object")]
    ProfileNotObject,
    /// The serialized profile exceeds the contract size.
    #[error("asset profile exceeds {max} bytes")]
    ProfileTooLarge {
        /// Contract maximum.
        max: usize,
    },
    /// A type-required profile field is missing or not a string.
    #[error("asset profile field '{field}' is required for asset type '{asset_type}'")]
    ProfileMissingField {
        /// Canonical asset type name.
        asset_type: &'static str,
        /// Required field name.
        field: &'static str,
    },
}

/// Library an asset belongs to.
///
/// `Media` is the default catalog type for generated and uploaded media. The
/// other types are authored library entities whose files are referenced
/// through slots instead of being catalog entries themselves.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssetType {
    /// Generated or uploaded media catalog entries.
    Media,
    /// Cloned or uploaded speakers (发音人).
    Voice,
    /// Character (人物角色) library entities.
    Character,
    /// Prop (道具) library entities.
    Prop,
    /// Scene (场景) library entities.
    Scene,
}

impl AssetType {
    /// Every canonical asset type.
    pub const ALL: [Self; 5] = [
        Self::Media,
        Self::Voice,
        Self::Character,
        Self::Prop,
        Self::Scene,
    ];

    /// @returns the canonical wire name.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Media => "media",
            Self::Voice => "voice",
            Self::Character => "character",
            Self::Prop => "prop",
            Self::Scene => "scene",
        }
    }

    /// Resolve an asset type from its wire name.
    ///
    /// Matching is case-insensitive and ignores surrounding whitespace.
    /// @param value - candidate wire name.
    /// @returns the matching type, or `None` when the name is not canonical.
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "media" => Some(Self::Media),
            "voice" => Some(Self::Voice),
            "character" => Some(Self::Character),
            "prop" => Some(Self::Prop),
            "scene" => Some(Self::Scene),
            _ => None,
        }
    }

    /// @returns whether the type is an authored library entity rather than a media entry.
    pub fn is_library_entity(self) -> bool {
        !matches!(self, Self::Media)
    }

    /// @returns the slot roles this type may reference.
    pub fn allowed_slot_roles(self) -> &'static [AssetSlotRole] {
        match self {
            Self::Media => &[],
            Self::Voice => &[
                AssetSlotRole::Cover,
                AssetSlotRole::Sample,
                AssetSlotRole::Preview,
            ],
            Self::Character => &[
                AssetSlotRole::Cover,
                AssetSlotRole::Face,
                AssetSlotRole::ThreeViewFront,
                AssetSlotRole::ThreeViewSide,
                AssetSlotRole::ThreeViewBack,
                AssetSlotRole::Costume,
                AssetSlotRole::Reference,
            ],
            Self::Prop => &[
                AssetSlotRole::Cover,
                AssetSlotRole::ThreeViewFront,
                AssetSlotRole::ThreeViewSide,
                AssetSlotRole::ThreeViewBack,
                AssetSlotRole::Reference,
            ],
            Self::Scene => &[
                AssetSlotRole::Cover,
                AssetSlotRole::SceneImage,
                AssetSlotRole::Reference,
            ],
        }
    }

    /// @returns whether this type may reference the slot role.
    pub fn allows_slot_role(self, role: AssetSlotRole) -> bool {
        self.allowed_slot_roles().contains(&role)
    }
}

impl std::fmt::Display for AssetType {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Reference role a slot plays inside an asset entity.
///
/// Canonical roles use a closed vocabulary so every library renders the same
/// way and generation pipelines can consume an asset without guessing which
/// image is the face or which audio clip is the reference sample.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssetSlotRole {
    /// Primary preview image or poster.
    Cover,
    /// Character face reference image.
    Face,
    /// Three-view sheet, front view.
    ThreeViewFront,
    /// Three-view sheet, side view.
    ThreeViewSide,
    /// Three-view sheet, back view.
    ThreeViewBack,
    /// Costume or outfit reference image.
    Costume,
    /// Catch-all secondary reference image.
    Reference,
    /// Scene establishing image.
    SceneImage,
    /// Cloned-voice reference audio sample.
    Sample,
    /// Short audio preview used for playback in the library.
    Preview,
}

impl AssetSlotRole {
    /// @returns the canonical wire name.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Cover => "cover",
            Self::Face => "face",
            Self::ThreeViewFront => "three_view_front",
            Self::ThreeViewSide => "three_view_side",
            Self::ThreeViewBack => "three_view_back",
            Self::Costume => "costume",
            Self::Reference => "reference",
            Self::SceneImage => "scene_image",
            Self::Sample => "sample",
            Self::Preview => "preview",
        }
    }

    /// Resolve a slot role from its wire name.
    ///
    /// @param value - candidate wire name.
    /// @returns the matching role, or `None` when the name is not canonical.
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "cover" => Some(Self::Cover),
            "face" => Some(Self::Face),
            "three_view_front" => Some(Self::ThreeViewFront),
            "three_view_side" => Some(Self::ThreeViewSide),
            "three_view_back" => Some(Self::ThreeViewBack),
            "costume" => Some(Self::Costume),
            "reference" => Some(Self::Reference),
            "scene_image" => Some(Self::SceneImage),
            "sample" => Some(Self::Sample),
            "preview" => Some(Self::Preview),
            _ => None,
        }
    }

    /// @returns whether the role belongs to the canonical three-view sheet.
    pub fn is_three_view(self) -> bool {
        matches!(
            self,
            Self::ThreeViewFront | Self::ThreeViewSide | Self::ThreeViewBack
        )
    }
}

impl std::fmt::Display for AssetSlotRole {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Caller-supplied slot reference: the drive node and the role it plays.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AssetSlotInput {
    /// Role played by this reference inside the asset.
    pub slot: AssetSlotRole,
    /// Drive node holding the referenced file.
    pub drive_node_id: String,
    /// Optional human label, for example a costume name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Optional explicit ordering; the array order is the default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<i32>,
}

/// Stored slot reference: the caller input plus the owning Drive space.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StoredAssetSlot {
    /// Role played by this reference inside the asset.
    pub slot: AssetSlotRole,
    /// Drive space owning the referenced node.
    pub drive_space_id: String,
    /// Drive node holding the referenced file.
    pub drive_node_id: String,
    /// Optional human label, for example a costume name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Optional explicit ordering; the array order is the default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<i32>,
}

/// Validate a caller-supplied slot set against an asset type.
///
/// The check is type-local: node existence and reader permission belong to the
/// route layer, which owns the Drive database and request context.
///
/// @param asset_type - asset type the slots belong to.
/// @param slots - caller-supplied slot references in display order.
/// @returns `Ok` when the slot set satisfies the contract.
pub fn validate_asset_slots(
    asset_type: AssetType,
    slots: &[AssetSlotInput],
) -> Result<(), AssetContractError> {
    if slots.len() > ASSET_SLOTS_MAX {
        return Err(AssetContractError::TooManySlots {
            actual: slots.len(),
            max: ASSET_SLOTS_MAX,
        });
    }
    let mut seen_nodes: Vec<&str> = Vec::with_capacity(slots.len());
    for slot in slots {
        if !asset_type.allows_slot_role(slot.slot) {
            return Err(AssetContractError::SlotRoleNotAllowedForType {
                slot: slot.slot.as_str(),
                asset_type: asset_type.as_str(),
            });
        }
        let node_id = slot.drive_node_id.trim();
        if node_id.is_empty() {
            return Err(AssetContractError::SlotNodeMissing(
                slot.slot.as_str().to_string(),
            ));
        }
        if seen_nodes.contains(&node_id) {
            return Err(AssetContractError::DuplicateSlotNode(node_id.to_string()));
        }
        seen_nodes.push(node_id);
        if slot
            .label
            .as_deref()
            .is_some_and(|label| label.chars().count() > ASSET_SLOT_LABEL_MAX_CHARS)
        {
            return Err(AssetContractError::SlotLabelTooLong {
                max: ASSET_SLOT_LABEL_MAX_CHARS,
            });
        }
    }
    Ok(())
}

/// Validate one asset profile object against an asset type.
///
/// Profiles stay extensible JSON so a new type field never needs a server
/// release; the contract fixes the shape (object), the size, and the fields a
/// type cannot operate without.
///
/// @param asset_type - asset type the profile belongs to.
/// @param profile - serialized profile object.
/// @returns `Ok` when the profile satisfies the contract.
pub fn validate_asset_profile(
    asset_type: AssetType,
    profile: &Value,
) -> Result<(), AssetContractError> {
    if !profile.is_object() {
        return Err(AssetContractError::ProfileNotObject);
    }
    let serialized_len = serde_json::to_vec(profile)
        .map_err(|_| AssetContractError::ProfileNotObject)?
        .len();
    if serialized_len > ASSET_PROFILE_MAX_BYTES {
        return Err(AssetContractError::ProfileTooLarge {
            max: ASSET_PROFILE_MAX_BYTES,
        });
    }
    if asset_type == AssetType::Voice {
        let linked = profile
            .get("voiceProfileId")
            .and_then(Value::as_str)
            .is_some_and(|value| !value.trim().is_empty());
        if !linked {
            return Err(AssetContractError::ProfileMissingField {
                asset_type: asset_type.as_str(),
                field: "voiceProfileId",
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn asset_type_wire_names_round_trip() {
        for asset_type in AssetType::ALL {
            assert_eq!(AssetType::parse(asset_type.as_str()), Some(asset_type));
            assert_eq!(asset_type.to_string(), asset_type.as_str());
        }
        assert_eq!(AssetType::parse(" Character "), Some(AssetType::Character));
        assert_eq!(AssetType::parse("unknown"), None);
    }

    #[test]
    fn only_non_media_types_are_library_entities() {
        assert!(!AssetType::Media.is_library_entity());
        for asset_type in AssetType::ALL {
            if asset_type != AssetType::Media {
                assert!(asset_type.is_library_entity());
            }
        }
    }

    #[test]
    fn slot_roles_are_scoped_to_their_asset_type() {
        assert!(AssetType::Character.allows_slot_role(AssetSlotRole::Face));
        assert!(AssetType::Character.allows_slot_role(AssetSlotRole::Costume));
        assert!(!AssetType::Scene.allows_slot_role(AssetSlotRole::Face));
        assert!(!AssetType::Prop.allows_slot_role(AssetSlotRole::Costume));
        assert!(AssetType::Voice.allows_slot_role(AssetSlotRole::Sample));
        assert!(!AssetType::Voice.allows_slot_role(AssetSlotRole::ThreeViewFront));
        assert!(!AssetType::Media.allows_slot_role(AssetSlotRole::Cover));
    }

    #[test]
    fn every_canonical_slot_role_round_trips() {
        let roles = [
            AssetSlotRole::Cover,
            AssetSlotRole::Face,
            AssetSlotRole::ThreeViewFront,
            AssetSlotRole::ThreeViewSide,
            AssetSlotRole::ThreeViewBack,
            AssetSlotRole::Costume,
            AssetSlotRole::Reference,
            AssetSlotRole::SceneImage,
            AssetSlotRole::Sample,
            AssetSlotRole::Preview,
        ];
        for role in roles {
            assert_eq!(AssetSlotRole::parse(role.as_str()), Some(role));
        }
        assert!(AssetSlotRole::ThreeViewSide.is_three_view());
        assert!(!AssetSlotRole::Cover.is_three_view());
    }

    fn slot(role: AssetSlotRole, node: &str) -> AssetSlotInput {
        AssetSlotInput {
            slot: role,
            drive_node_id: node.to_string(),
            label: None,
            sort_order: None,
        }
    }

    #[test]
    fn slot_sets_reject_wrong_role_for_asset_type() {
        let error = validate_asset_slots(AssetType::Prop, &[slot(AssetSlotRole::Face, "node-1")])
            .expect_err("prop must not accept a face slot");
        assert_eq!(
            error,
            AssetContractError::SlotRoleNotAllowedForType {
                slot: "face",
                asset_type: "prop",
            }
        );
    }

    #[test]
    fn slot_sets_reject_missing_and_duplicate_nodes() {
        let missing = validate_asset_slots(
            AssetType::Character,
            &[slot(AssetSlotRole::Face, "   ")],
        )
        .expect_err("a slot without a node is invalid");
        assert_eq!(
            missing,
            AssetContractError::SlotNodeMissing("face".to_string())
        );

        let duplicate = validate_asset_slots(
            AssetType::Character,
            &[
                slot(AssetSlotRole::Face, "node-1"),
                slot(AssetSlotRole::Cover, "node-1"),
            ],
        )
        .expect_err("one node must not fill two slots");
        assert_eq!(
            duplicate,
            AssetContractError::DuplicateSlotNode("node-1".to_string())
        );
    }

    #[test]
    fn slot_sets_bound_the_reference_count() {
        let slots: Vec<AssetSlotInput> = (0..=ASSET_SLOTS_MAX)
            .map(|index| slot(AssetSlotRole::Costume, &format!("node-{index}")))
            .collect();
        let error = validate_asset_slots(AssetType::Character, &slots)
            .expect_err("too many slots must be rejected");
        assert_eq!(
            error,
            AssetContractError::TooManySlots {
                actual: ASSET_SLOTS_MAX + 1,
                max: ASSET_SLOTS_MAX,
            }
        );
    }

    #[test]
    fn slot_sets_accept_three_view_sheets() {
        validate_asset_slots(
            AssetType::Character,
            &[
                slot(AssetSlotRole::Face, "face"),
                slot(AssetSlotRole::ThreeViewFront, "front"),
                slot(AssetSlotRole::ThreeViewSide, "side"),
                slot(AssetSlotRole::ThreeViewBack, "back"),
                slot(AssetSlotRole::Costume, "costume-a"),
                slot(AssetSlotRole::Costume, "costume-b"),
            ],
        )
        .expect("a character sheet with two costumes is valid");
    }

    #[test]
    fn profiles_must_be_objects() {
        let error = validate_asset_profile(AssetType::Scene, &json!([]))
            .expect_err("arrays are not profiles");
        assert_eq!(error, AssetContractError::ProfileNotObject);
    }

    #[test]
    fn profiles_bound_the_serialized_size() {
        let oversized = json!({ "background": "x".repeat(ASSET_PROFILE_MAX_BYTES) });
        let error = validate_asset_profile(AssetType::Character, &oversized)
            .expect_err("oversized profiles must be rejected");
        assert_eq!(
            error,
            AssetContractError::ProfileTooLarge {
                max: ASSET_PROFILE_MAX_BYTES,
            }
        );
    }

    #[test]
    fn voice_profiles_require_a_linked_voice_profile() {
        let error = validate_asset_profile(AssetType::Voice, &json!({ "name": "narrator" }))
            .expect_err("a voice asset must link its voice profile");
        assert_eq!(
            error,
            AssetContractError::ProfileMissingField {
                asset_type: "voice",
                field: "voiceProfileId",
            }
        );
        validate_asset_profile(
            AssetType::Voice,
            &json!({ "voiceProfileId": "vp-1", "status": "ready" }),
        )
        .expect("a linked voice profile is valid");
    }

    #[test]
    fn character_profiles_accept_documented_fields() {
        validate_asset_profile(
            AssetType::Character,
            &json!({
                "gender": "female",
                "ageRange": "25-35",
                "role": "lead",
                "personality": ["calm", "decisive"],
                "appearance": "short black hair, scar on left brow",
                "voiceAssetId": "asset_voice_1",
            }),
        )
        .expect("documented character fields are valid");
    }
}
