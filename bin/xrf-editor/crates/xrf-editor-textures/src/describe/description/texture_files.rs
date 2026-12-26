use std::path::{Path, PathBuf};

use xrf_vfs::XrayAssetType;

/// Two files of a texture, `.dds` and `.thm`, which differ only in extension.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TextureFiles {
  /// Path of the `.dds` with the pixels.
  pub texture: PathBuf,
  /// Path of the `.thm` descriptor, which may not exist yet.
  pub descriptor: PathBuf,
}

impl TextureFiles {
  /// Returns both files of the texture, given the path of either.
  pub(crate) fn of(path: &Path) -> Self {
    Self {
      texture: Self::sibling(path, XrayAssetType::Dds),
      descriptor: Self::sibling(path, XrayAssetType::Thm),
    }
  }

  /// Returns `path` with the extension of `asset_type`.
  fn sibling(path: &Path, asset_type: XrayAssetType) -> PathBuf {
    asset_type.get_rules().map_or_else(
      || path.to_path_buf(),
      |rules| path.with_extension(rules.extension.as_str()),
    )
  }
}
