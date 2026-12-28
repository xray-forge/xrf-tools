use std::path::{Path, PathBuf};

use xray_thm::{ThmBumpChunk, ThmFile};
use xrf_dds::DdsMipFilter;

use crate::bump::GenerateBumpFormat;

/// Settings `DXTCompressBump` reads from a bump descriptor.
///
/// The descriptor's format and mip settings are ignored for the SDK's own `fmt0`, DXT5 with a box chain.
#[derive(Clone, Debug, PartialEq)]
pub struct BuildTextureBumpPair {
  /// Depth of the derived relief, `bump_virtual_height`.
  pub virtual_height: f32,
  /// Texture whose normals replace the derived ones, `ext_normal_map_name`, when the descriptor names one.
  pub normal_map: Option<String>,
}

impl BuildTextureBumpPair {
  /// Format of both halves, `fmt0.fmt`, whatever the descriptor's own.
  ///
  /// A descriptor cannot name BC7, so rebuilding a pair generated as BC7 returns it to this format.
  pub const FORMAT: GenerateBumpFormat = GenerateBumpFormat::Bc3;

  /// Kernel both halves are reduced with, `fmt0`'s default, whatever the descriptor's own filter.
  pub const MIP_FILTER: DdsMipFilter = DdsMipFilter::Box;

  /// Reads the pair settings of a bump descriptor.
  pub fn of(file: &ThmFile) -> Self {
    Self {
      virtual_height: file
        .bump
        .as_ref()
        .map_or(ThmBumpChunk::DEFAULT_VIRTUAL_HEIGHT, |bump| bump.virtual_height),
      normal_map: file.ext_normal_map_name.clone().filter(|name| !name.is_empty()),
    }
  }

  /// Returns the bump's name for `destination`, its path without the extension, as `DXTCompressBump` takes it.
  pub fn bump_of(destination: &Path) -> PathBuf {
    destination.with_extension("")
  }
}
