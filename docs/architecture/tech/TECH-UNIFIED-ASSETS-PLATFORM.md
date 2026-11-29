# SDKWork Assets — Unified Asset Management Platform

> Authority: `ASSET_SPEC.md`, `MEDIA_RESOURCE_SPEC.md`, `DRIVE_SPEC.md`, `API_SPEC.md`.

## 1. Role

SDKWork Assets is the **unified asset management platform** for AI-generated and user-owned assets:

- **One catalog** (`AssetItem` over Drive nodes, `assetId === driveNodeId`)
- **One asset taxonomy** (`assetType`: media, voice, character, prop, scene)
- **One canonical media model** (`MediaResource`, `MediaArtifactBatch`)
- **One multi-artifact ingestion pipeline** (1 generation → N files)
- **One Drive-backed persistence model** (`ai_generated` space → global `/assets` catalog)
- **One CloudRouter integration boundary** for modality backends

Assets **owns** catalog semantics, the unified asset taxonomy, and the `/app/v3/api/assets*` HTTP authority. Assets **does not** own object storage, Drive spaces and nodes, or upload sessions — those remain in `sdkwork-drive`, and the catalog keeps its metadata in Drive's `dr_drive_node` / `dr_drive_node_property` tables.

## 2. Layered architecture

```text
┌─────────────────────────────────────────────────────────────────┐
│ Clients: sdkwork-assets-pc, Playground, modality PC apps        │
└────────────────────────────┬────────────────────────────────────┘
                             │ @sdkwork/assets-core, @sdkwork/drive-app-sdk
┌────────────────────────────▼────────────────────────────────────┐
│ sdkwork-assets (THIS REPO)                                       │
│  apps/sdkwork-assets-common/packages/sdkwork-assets-core          │
│  crates/sdkwork-assets-contract        Rust canonical types      │
│  crates/sdkwork-assets-ingestion       Drive import plan         │
│  crates/sdkwork-assets-ingestion-drive Drive uploader execution  │
│  crates/sdkwork-assets-bridge-image    Image modality bridge     │
│  apps/sdkwork-assets-pc                  PC browser client         │
└────────────────────────────┬────────────────────────────────────┘
                             │ Drive uploader + /app/v3/api/assets*
┌────────────────────────────▼────────────────────────────────────┐
│ sdkwork-drive                                                    │
│  ai_generated spaces, nodes, global assets catalog               │
└─────────────────────────────────────────────────────────────────┘

Modality backends (image, video, music, audio):
  cloudrouter_open_sdk::SdkworkAiClient → normalize → assets-ingestion
```

## 3. Asset taxonomy (orthogonal dimensions)

| Dimension | Authority | Purpose |
| --- | --- | --- |
| `MediaKind` | `MEDIA_RESOURCE_SPEC` / `@sdkwork/assets-core` | Content type: image, video, audio, voice, document, archive, model, other |
| `MediaSource` | same | Reference mode: drive, external_url, provider_asset, generated, data_url |
| `AssetItem.assetKind` | derived from the Drive content type | Catalog filter: file, image, video, audio, document, model, other |
| `AssetItem.assetType` | `ASSET_SPEC` §4 | Business library: media, voice, character, prop, scene |
| `AssetItem.profile` | `ASSET_SPEC` §5 | Extensible per-type metadata object (≤16 KiB) |
| `AssetItem.slots` | `ASSET_SPEC` §6 | Ordered typed file references (face, three-view, costume, voice sample) |
| `AssetItem.sourceType` | `sdkwork-drive` | Business origin: upload, ai_generated, imported, edited, system |
| `MediaArtifactBatch` | `sdkwork-assets-ingestion` | Pre-import multi-output orchestration |
| `AssetGalleryType` | PC UI view-model | Display grouping: image, video, speech, sound, music |

`assetKind` answers "what file is this"; `assetType` answers "which library owns it, and which profile and slots apply". Mapping helpers live in `@sdkwork/assets-core/asset-mapping` (`mediaKindToAssetKind`, `assetItemToMediaResource`, `galleryTypeFromMediaKind`).

## 4. Core domain model

### 4.1 MediaArtifactBatch

Every generation command produces a **batch**, not a single file:

| Modality | Provider reality | Batch mapping |
| --- | --- | --- |
| Image | N images per job | `artifacts[0..N-1]` |
| Video | N renders / variants | same |
| Music | up to 16 Suno variants | same |
| Audio | speech + waveform + metadata | same |
| Model | weights + config + tokenizer | `kind: model` entries |

### 4.2 Lifecycle

```text
ProviderAsset (transient URL)
  → MediaArtifact (normalized, indexed)
  → DriveImportPlan (per artifact)
  → ImportedMediaArtifact (drive node + MediaResource snapshot)
  → AssetCatalogRef (Drive /assets entry; assetId = driveNodeId)
```

### 4.3 MediaResource

Full schema per `MEDIA_RESOURCE_SPEC §3`, implemented in:

- TypeScript: `apps/sdkwork-assets-common/packages/sdkwork-assets-core/src/mediaResource.ts`
- Rust: `crates/sdkwork-assets-contract/src/media_resource.rs`

Required fields: `kind`, `source`. Drive-backed persisted resources use `source = drive`, `uri = drive://spaces/{spaceId}/nodes/{nodeId}`, `id = {nodeId}`.

AI-generated imports attach `ai.provenance = generated` and `ai.generationTaskId` during ingestion planning.

### 4.4 Asset types, profiles, and slots

Implemented in `crates/sdkwork-assets-contract/src/asset_type.rs`; authority `ASSET_SPEC.md`.

| Concept | Storage | Constraint |
| --- | --- | --- |
| `assetType` | property `global.asset.type` (absent = `media`) | closed set: media, voice, character, prop, scene |
| `profile` | property `global.asset.profile` (JSON text) | object, ≤16 KiB, per-type required fields |
| `slots` | property `global.asset.slots` (JSON array) | ≤32 references, closed slot vocabulary per type, one node per slot, `file` nodes only |

A library entity is a `virtual_reference` node: its face image, three-view sheet, costumes, scene image, or voice sample are slot references to Drive file nodes and are deliberately **not** registered as media catalog entries. The route layer validates the type vocabulary, the profile shape, and every slot node (existence plus reader ACL) before it writes anything, so an invalid request never leaves an orphan asset. Listing resolves type, profile, and slots for a whole page with one property query.

Speakers are the one library type whose lifecycle is owned elsewhere: `sdkwork-voice` owns the clone task, consent, and provider voice id, and the catalog profile mirrors `status` and `providerVoiceId` so a library can render without a second request per row.

## 5. API ownership

| Capability | Owning repo | Path prefix |
| --- | --- | --- |
| Global asset catalog | sdkwork-assets | `/app/v3/api/assets*` |
| Image generation | sdkwork-image | `/app/v3/api/image/generations*` |
| Video generation | sdkwork-video | `/app/v3/api/video/generations*` |
| Music generation | sdkwork-music | `/app/v3/api/music/generations*` |
| Audio generation | sdkwork-audio | `/app/v3/api/audio/generations/*` |
| Playground facade | sdkwork-generations | `/app/v3/api/generations/*` |
| Provider relay | sdkwork-cloudrouter | `/v1/*` open-sdk |

## 6. Package map

| Package | Language | Role |
| --- | --- | --- |
| `sdkwork-assets-contract` | Rust | Canonical types, unified asset type/profile/slot taxonomy |
| `sdkwork-assets-ingestion` | Rust | Batch planning, CloudRouter boundary |
| `sdkwork-assets-ingestion-drive` | Rust | Drive uploader command builder |
| `sdkwork-assets-bridge-image` | Rust | Image modality bridge |
| `@sdkwork/assets-core` | TypeScript | Contracts, ingestion planning, catalog mapping |
| `@sdkwork/assets-pc-*` | TypeScript | PC client UI |

## 7. CloudRouter integration

Modality Rust services integrate **`cloudrouter-open-sdk`** only. After provider normalization:

```rust
let plan = IngestionPlanBuilder::plan_drive_import(&batch, &context)?;
// execute via sdkwork-assets-ingestion-drive
```

Raw provider HTTP from modality services is forbidden.

## 8. Cross-repository consumers

| Consumer | Integration |
| --- | --- |
| `@sdkwork/image-contracts` | Re-exports `@sdkwork/assets-core` (`SdkworkMediaResource` alias) |
| `@sdkwork/generations-pc-workspace` | Uses `@sdkwork/assets-pc-commons` + `readMediaResourceUrl` |
| `sdkwork-image-generation-runtime-service` | Executes imports via `sdkwork-assets-bridge-image` + `sdkwork-assets-ingestion-drive` |
| `@sdkwork/assets-app-sdk` | Owns global `AssetItem` catalog operations |
| `@sdkwork/drive-app-sdk` | Owns uploader/storage; OpenAPI `MediaResource` aligned to spec |

Verification: `node --test tests/cross-repo-media-alignment.test.mjs` from `sdkwork-assets` root.

## 9. Known limitations

**Drive standalone embeds the catalog route surface.** `sdkwork-drive`'s route crate cannot depend on this route crate (this crate already depends on it), so the Drive standalone deployment carries a copy of the catalog handlers. That copy serves the fields it was built with and does not yet serve `assetType`, `profile`, or `slots`: only a federated gateway assembly serves the unified asset libraries. `ASSET_SPEC.md` section 11 records the rule — the embedded copy must not diverge on the fields it already serves and must be extended in the same change once a Drive-hosted surface consumes the new dimension. Closing the gap properly means extracting the catalog projection into a crate both route surfaces can depend on.

**Generated SDK is a build artifact.** After any OpenAPI change, run `pnpm sdk:generate`; `pnpm sdk:check` only validates the OpenAPI document, not the generated tree.

## 10. Verification
```bash
# From sdkwork-assets root
cargo test --workspace
pnpm --filter @sdkwork/assets-core test
pnpm sdk:generate            # regenerate the app SDK after an OpenAPI change
pnpm verify
# From the workspace root
node ../sdkwork-specs/tools/check-asset-standard.mjs --workspace ..
```

Authority: `ASSET_SPEC.md`, `MEDIA_RESOURCE_SPEC.md`, `DRIVE_SPEC.md`, `API_SPEC.md`, `NAMING_SPEC.md`.
