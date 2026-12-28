use serde::Serialize;
use xray_level::{LevelFile, LevelShaderEntry};
use xray_shaders::ShaderLibraryFile;
use xrf_error::XrfResult;
use xrf_vfs::XrayAssetType;

use crate::describe::description::ArchiveReference;
use crate::describe::level::bundle::{ArchiveLevelBundle, ArchiveLevelSurface};
use crate::describe::source::ArchiveDescribeSource;

/// Description of a compiled level bundle.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveLevelDescription {
  pub bundle: ArchiveLevelBundle,
  pub surfaces: Vec<ArchiveLevelSurface>,
}

impl ArchiveLevelDescription {
  /// Reads the bundle of an entry, and resolves its textures and its shader names in the browsed subject.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry cannot be read or is not a level bundle, as another file named `level` would not
  /// be.
  pub fn read(source: &ArchiveDescribeSource<'_>, name: &str) -> XrfResult<Self> {
    let file: LevelFile = LevelFile::read_from_bytes(source.read_bytes(name)?)?;

    // The engine loads the blender library from the root of the open tree.
    let entry: Option<String> = source.find_entry(XrayAssetType::SHADER_LIBRARY_PATH);
    let library: Option<ShaderLibraryFile> = entry.as_deref().and_then(|entry| Self::read_library(source, entry));
    let entries: &[LevelShaderEntry] = file.shaders.as_ref().map_or(&[], |shaders| shaders.entries.as_slice());

    let surfaces: Vec<ArchiveLevelSurface> = ArchiveLevelSurface::of_all(source, entries, library.as_ref());

    Ok(Self {
      bundle: ArchiveLevelBundle::of(
        file.header.xrlc_version,
        file.header.xrlc_quality,
        &surfaces,
        entry.map(|_| ArchiveReference::of_path(source, XrayAssetType::SHADER_LIBRARY_PATH)),
        file.shaders.is_some(),
      ),
      surfaces,
    })
  }

  /// Reads the blender library of the browsed subject, or returns `None` when it cannot be read.
  fn read_library(source: &ArchiveDescribeSource<'_>, entry: &str) -> Option<ShaderLibraryFile> {
    ShaderLibraryFile::read_from_bytes(source.read_bytes(entry).ok()?).ok()
  }
}
