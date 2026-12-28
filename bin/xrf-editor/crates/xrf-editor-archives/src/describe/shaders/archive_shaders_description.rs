use serde::Serialize;
use xray_shaders::ShaderLibraryFile;
use xrf_error::XrfResult;

use crate::describe::shaders::archive_shaders_blender::ArchiveShadersBlender;
use crate::describe::shaders::archive_shaders_library::ArchiveShadersLibrary;
use crate::describe::source::ArchiveDescribeSource;

/// Description of the blender library.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveShadersDescription {
  pub library: ArchiveShadersLibrary,
  pub blenders: Vec<ArchiveShadersBlender>,
}

impl ArchiveShadersDescription {
  /// Reads the blender library of an entry and resolves the textures its blenders bind.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry cannot be read, has no blender chunk, or defines a shader name twice, which the
  /// engine refuses too.
  pub fn read(source: &ArchiveDescribeSource<'_>, name: &str) -> XrfResult<Self> {
    let file: ShaderLibraryFile = ShaderLibraryFile::read_from_bytes(source.read_bytes(name)?)?;

    let blenders: Vec<ArchiveShadersBlender> = ArchiveShadersBlender::of_all(source, file.blenders());

    Ok(Self {
      library: ArchiveShadersLibrary::of(&blenders),
      blenders,
    })
  }
}
