use xrf_dds::{DdsFile, RgbaImage};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{FileSource, HostRelativePath};

/// How the SDK's compilers name and find the textures `build.prj` names in the textures (`$game_textures$`).
pub(crate) struct CompilerTextures;

impl CompilerTextures {
  /// The texture the compilers take without loading its `.thm` or image, the merged impostors' atlas.
  pub(crate) const UNLOADED: &'static str = "level_lods";

  /// A texture's name as the compilers look it up: `build.prj`'s, cut at its first dot and lowered.
  pub(crate) fn get_name(name: &str) -> String {
    name.split('.').next().unwrap_or_default().to_ascii_lowercase()
  }

  /// A texture's file below the textures, `<name>.<extension>`, for a name [`Self::get_name`] gave.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the name names no file below a root: one carrying a drive, holding a name Windows
  /// reserves, or empty.
  pub(crate) fn get_path(name: &str, extension: &str) -> XrfResult<HostRelativePath> {
    Ok(HostRelativePath::new_file(name, "Texture name")?.with_extension(extension))
  }

  /// A texture's file in `textures`, or `None` where they hold none.
  ///
  /// # Errors
  ///
  /// As [`Self::get_path`], or when the file is there but cannot be read.
  pub(crate) fn read(textures: &dyn FileSource, name: &str, extension: &str) -> XrfResult<Option<Vec<u8>>> {
    textures.read(&Self::get_path(name, extension)?)
  }

  /// The top image of an implicitly lit texture's `.dds` in `textures`.
  ///
  /// # Errors
  ///
  /// Returns an error when the textures hold no such image, or it does not read.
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
