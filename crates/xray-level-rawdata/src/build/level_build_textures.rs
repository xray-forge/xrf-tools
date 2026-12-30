use xrf_dds::DdsFile;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{FileSource, HostRelativePath};
use xrf_image::RgbaImage;

use crate::scene::level_scene_texture_file::LevelSceneTextureFile;

/// Textures a build merges into its atlases, taken from memory first (a decompile's own), else read as `.dds` from the
/// textures source.
///
/// A held texture standing in for a library object's own ([`LevelSceneTextureFile::is_library`]) is used only when the
/// source lacks it.
#[derive(Clone, Copy, Default)]
pub(crate) struct LevelBuildTextures<'a> {
  source: Option<&'a dyn FileSource>,
  held: &'a [LevelSceneTextureFile],
}

impl<'a> LevelBuildTextures<'a> {
  pub(crate) fn new(source: Option<&'a dyn FileSource>, held: &'a [LevelSceneTextureFile]) -> Self {
    Self { source, held }
  }

  /// Returns whether there is any texture to read, held or named.
  pub(crate) fn is_available(&self) -> bool {
    self.source.is_some() || !self.held.is_empty()
  }

  /// Reads the top mip level of texture `name`, such as `lod\lod_tree`; `kind` names its use in an error.
  ///
  /// # Errors
  ///
  /// Returns an error when the texture is neither held nor in the source, or does not decode.
  pub(crate) fn read(&self, kind: &str, name: &str) -> XrfResult<RgbaImage> {
    let path: HostRelativePath = LevelSceneTextureFile::get_relative_path(name)?;
    let decode = |bytes: &[u8], from: &str| {
      DdsFile::read_from_bytes(bytes)
        .and_then(|file| file.decode_rgba(0))
        .map_err(|error| XrfError::invalid(format!("{kind} '{name}' {from} does not read: {error}")))
    };

    if let Some(held) = self.held.iter().find(|held| held.name.eq_ignore_ascii_case(name)) {
      if held.is_library
        && let Some(source) = self.source
        && let Some(bytes) = source.read(&path)?
      {
        return decode(&bytes, &format!("read from {}", source.describe()));
      }

      return decode(&held.bytes, "held in memory");
    }

    let source: &dyn FileSource = self
      .source
      .ok_or_else(|| XrfError::invalid(format!("{kind} '{name}' is not held and no textures root is named")))?;
    let bytes: Vec<u8> = source.read(&path)?.ok_or_else(|| {
      XrfError::invalid(format!(
        "{kind} '{name}' was not read from {}: no such file",
        source.describe()
      ))
    })?;

    decode(&bytes, &format!("read from {}", source.describe()))
  }
}
