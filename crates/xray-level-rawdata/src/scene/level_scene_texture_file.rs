use std::path::{Path, PathBuf};

use xrf_error::XrfResult;
use xrf_fs::HostRelativePath;

/// Texture the objects of a decompiled scene need for the Build, such as a tree model's impostor strip, written under
/// the game textures root (`$game_textures$`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LevelSceneTextureFile {
  /// Name under the textures root without the extension, such as `lod\lod_<model>`.
  pub name: String,
  /// Bytes of the DDS file.
  pub bytes: Vec<u8>,
  /// Whether it stands in for a texture of the game or the library, such as a library tree's impostor strip cut from the
  /// level.
  ///
  /// A textures root that holds the original keeps it.
  pub is_stand_in: bool,
}

impl LevelSceneTextureFile {
  /// Extension the name leaves off.
  pub const EXTENSION: &'static str = "dds";

  /// Returns the texture's path under `textures_root`.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::get_named_path`].
  pub fn get_path(&self, textures_root: &Path) -> XrfResult<PathBuf> {
    Self::get_named_path(textures_root, &self.name)
  }

  /// Returns whether `path` already holds the original texture, which a write keeps.
  pub(crate) fn is_held_at(&self, path: &Path) -> bool {
    self.is_stand_in && path.exists()
  }

  /// Returns the path of the texture `name` under `textures_root`, as the editor resolves `$game_textures$`.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the name is empty, climbs out of the root with `..`, has a drive, or holds a name
  /// Windows reserves.
  pub fn get_named_path(textures_root: &Path, name: &str) -> XrfResult<PathBuf> {
    Ok(textures_root.join(Self::get_relative_path(name)?))
  }

  /// Returns the path of the texture `name` relative to the textures root.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::get_named_path`].
  pub fn get_relative_path(name: &str) -> XrfResult<HostRelativePath> {
    Ok(HostRelativePath::new_file(name, "Texture name")?.with_extension(Self::EXTENSION))
  }
}
