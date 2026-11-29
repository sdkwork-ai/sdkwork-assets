/** Extensible per-type asset profile. Canonical fields are defined by ASSET_SPEC.md section 5 (common: summary, language; per type: speaker, character, prop, and scene fields). The wire contract fixes the shape (JSON object) and the 16 KiB serialized bound; additional fields are preserved on round-trip. */
export type AssetProfile = Record<string, unknown>;
