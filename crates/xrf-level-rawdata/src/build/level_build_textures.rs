use xrf_dds::{DdsFile, RgbaImage};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{FileSource, HostRelativePath};

use crate::scene::level_scene_texture_file::LevelSceneTextureFile;

/// The textures a build merges into its atlases: those held in memory (a decompile's own) before those in the textures
/// (`$game_textures$`), each read as `Surface_Load` reads its `.dds`.
///
/// A held texture standing in for a library object's own gives way to the textures', as a written decompile keeps it
/// ([`LevelSceneTextureFile::is_library`]).
#[derive(Clone, Copy, Default)]
pub(crate) struct LevelBuildTextures<'a> {
  source: Option<&'a dyn FileSource>,
  held: &'a [LevelSceneTextureFile],
}

impl<'a> LevelBuildTextures<'a> {
  pub(crate) fn new(source: Option<&'a dyn FileSource>, held: &'a [LevelSceneTextureFile]) -> Self {
    Self { source, held }
  }

  /// Whether any texture can be read: textures are named or some are held.
  pub(crate) fn is_available(&self) -> bool {
    self.source.is_some() || !self.held.is_empty()
  }

  /// The top mip level of texture `name`, such as `lod\lod_tree`; `kind` names what it is for in an error.
  ///
  /// # Errors
  ///
  /// Returns an error when the texture is neither held nor in the textures named, or does not decode.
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
