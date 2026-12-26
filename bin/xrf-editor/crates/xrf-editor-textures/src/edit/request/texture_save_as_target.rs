use serde::{Deserialize, Serialize};
use xrf_vfs::XrayRoots;

/// Texture a Save as copies, and the name of the copy.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TextureSaveAsTarget {
  /// Roots the texture was opened from, which the copy is written into.
  pub roots: XrayRoots,
  /// Texture name of the original, such as `ston\ston_beton05`.
  pub reference: String,
  /// Texture name of the copy in the same form, never a path on disk.
  pub destination: String,
}
