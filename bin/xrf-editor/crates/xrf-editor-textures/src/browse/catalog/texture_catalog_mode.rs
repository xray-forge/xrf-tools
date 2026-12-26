use serde::{Deserialize, Serialize};

/// Addressing of a texture catalog's rows.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TextureCatalogMode {
  /// Game tree, archives included, listed by engine reference. Files outside `textures\` are only counted.
  #[default]
  Roots,
  /// Plain directory, each texture and descriptor under it addressed by file path.
  LooseDirectory,
}
