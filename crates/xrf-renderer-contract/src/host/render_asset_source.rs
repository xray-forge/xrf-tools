use xrf_error::XrfResult;

/// Source of the renderer's files; the application reads them, and the renderer never opens one itself.
pub trait RenderAssetSource: Send + Sync + 'static {
  /// Returns the scope a texture reference resolves in.
  ///
  /// Two sources with the same scope for a reference read the same file, so the renderer loads it once for both. A
  /// level's texture found in the shared tree has the shared tree's scope. The scope changes only when the file moves
  /// (`forget_textures`).
  fn get_texture_scope(&self, reference: &str) -> &str;

  /// Returns the texture coarseness of this source from 0 to 4, or `None` to follow `RenderSettings::texture_lod`.
  ///
  /// Sources of one scope share a texture only when they return the same value. The value must not change while the
  /// source lives.
  fn get_texture_lod(&self) -> Option<u32> {
    None
  }

  /// Reads the texture that a surface names, or returns `None` when the roots hold none.
  ///
  /// # Errors
  ///
  /// Returns an error when the texture exists but cannot be read.
  fn read_texture(&self, reference: &str) -> XrfResult<Option<Vec<u8>>>;

  /// Reads the frame list (`textures\<reference>.seq`) that makes a texture a sequence, or returns `None` when it has
  /// none.
  ///
  /// Like `CTexture::Load`, it looks in the shared tree before the texture itself.
  ///
  /// # Errors
  ///
  /// Returns an error when the list exists but cannot be read.
  fn read_texture_sequence(&self, _reference: &str) -> XrfResult<Option<Vec<u8>>> {
    Ok(None)
  }

  /// Returns whether the texture is a sequence, which is read alike whatever a surface draws with it.
  ///
  /// The render thread asks at every request, so a source that reads files answers from what it resolved before.
  fn is_texture_sequence(&self, reference: &str) -> bool {
    self
      .read_texture_sequence(reference)
      .is_ok_and(|sequence| sequence.is_some())
  }

  /// Returns whether the game loads a texture one step coarser than the others, as its `reduce_lod_texture_list` asks
  /// by part of the reference.
  fn is_texture_reduced(&self, _reference: &str) -> bool {
    false
  }

  /// Forgets where textures with these file names resolved, found or not, so the next read finds their changed files.
  ///
  /// The names are lowercase, without directory or extension.
  fn forget_textures(&self, _names: &[String]) {}

  /// Returns a stamp that changes with the texture's file, or `None` for a texture in an archive or not found.
  fn get_texture_stamp(&self, _reference: &str) -> Option<u64> {
    None
  }
}

/// Returns the lowercase file name of a texture reference, without its directories and image extension.
pub fn get_texture_name(reference: &str) -> String {
  let reference: &str = strip_texture_extension(reference);

  reference.rsplit(['\\', '/']).next().unwrap_or(reference).to_lowercase()
}

/// Returns a texture reference without the image extension it may be authored with, as the engine does
/// (`fix_texture_name`): both name the same file.
pub fn strip_texture_extension(reference: &str) -> &str {
  const EXTENSIONS: [&str; 4] = ["tga", "dds", "bmp", "ogm"];

  match reference.rsplit_once('.') {
    Some((stem, extension)) if EXTENSIONS.iter().any(|known| extension.eq_ignore_ascii_case(known)) => stem,
    _ => reference,
  }
}
