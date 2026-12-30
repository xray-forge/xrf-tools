use std::path::{Path, PathBuf};

use xrf_dds::DdsMipFilter;

use crate::bump::GenerateBumpFormat;

/// Settings of a built bump pair.
#[derive(Clone, Debug, PartialEq)]
pub struct BuildTextureBumpPair {
  /// Depth of the derived normals and of the stored height, which
  /// [`crate::GenerateBumpOptions::DEFAULT_VIRTUAL_HEIGHT`] leaves unscaled.
  pub virtual_height: f32,
  /// Kernel both halves are reduced with.
  pub mip_filter: DdsMipFilter,
  /// Format of both halves.
  pub format: GenerateBumpFormat,
}

impl BuildTextureBumpPair {
  /// Returns the bump's name for `destination`, its path without the extension, as `DXTCompressBump` takes it.
  pub fn bump_of(destination: &Path) -> PathBuf {
    destination.with_extension("")
  }
}
