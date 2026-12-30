use xrf_dds::DdsFile;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{FileSource, HostRelativePath};
use xrf_image::RgbaImage;

/// Names and reads the textures of `build.prj` as the SDK compilers do, from `$game_textures$`.
pub(crate) struct CompilerTextures;

impl CompilerTextures {
  /// Atlas of the merged impostors, which the compilers use without loading a `.thm` or image.
  pub(crate) const UNLOADED: &'static str = "level_lods";

  /// Returns the compilers' lookup name: a `build.prj` name cut at its first dot and lowercased.
  pub(crate) fn get_name(name: &str) -> String {
    name.split('.').next().unwrap_or_default().to_ascii_lowercase()
  }

  /// Returns the relative path `<name>.<extension>` for a name from [`Self::get_name`].
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the name is empty, has a drive or is one Windows reserves.
  pub(crate) fn get_path(name: &str, extension: &str) -> XrfResult<HostRelativePath> {
    Ok(HostRelativePath::new_file(name, "Texture name")?.with_extension(extension))
  }

  /// Reads a texture's file from `textures`, or returns `None` when it does not exist.
  ///
  /// # Errors
  ///
  /// Returns an error when [`Self::get_path`] refuses the name, or an existing file cannot be read.
  pub(crate) fn read(textures: &dyn FileSource, name: &str, extension: &str) -> XrfResult<Option<Vec<u8>>> {
    textures.read(&Self::get_path(name, extension)?)
  }

  /// Reads the top image of an implicitly lit texture's `.dds`.
  ///
  /// # Errors
  ///
  /// Returns an error when the image is missing or cannot be read.
  pub(crate) fn read_implicit_image(textures: &dyn FileSource, name: &str) -> XrfResult<RgbaImage> {
    let bytes: Vec<u8> = Self::read(textures, name, "dds")?.ok_or_else(|| {
      XrfError::not_found(format!(
        "The implicitly lit texture {name} has no .dds in {}",
        textures.describe()
      ))
    })?;

    DdsFile::read_from_bytes(&bytes)?.decode_rgba(0)
  }
}
