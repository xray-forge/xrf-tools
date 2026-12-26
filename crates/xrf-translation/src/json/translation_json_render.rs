use std::io::ErrorKind;
use std::path::Path;

use xrf_error::{XrfError, XrfResult};
use xrf_fs::{StagedFile, format_path};
use xrf_text::LineEndings;

use crate::json::translation_json_canon::TranslationJsonCanon;
use crate::text::translation_json::TranslationJson;

/// Rewrite of one source, with the current contents of its file.
pub(crate) struct TranslationJsonRender {
  /// Rendered bytes of the source.
  pub bytes: Vec<u8>,
  /// Current bytes of the file, or `None` when it does not exist.
  pub existing: Option<Vec<u8>>,
}

impl TranslationJsonRender {
  /// Renders the new contents of one source without writing them; without `line_endings` the file keeps its own.
  ///
  /// # Errors
  ///
  /// Returns an error when an existing file cannot be read, or the document cannot be rendered.
  pub(crate) fn render(path: &Path, document: &TranslationJson, line_endings: Option<LineEndings>) -> XrfResult<Self> {
    let existing: Option<Vec<u8>> = match xrf_fs::read(path) {
      Ok(bytes) => Some(bytes),
      // Not a failure, since an import creates new sources.
      Err(error) if error.kind() == ErrorKind::NotFound => None,
      Err(error) => return Err(XrfError::from(error)),
    };

    let bytes: Vec<u8> = TranslationJsonCanon::encode_document(
      &format_path(path).to_string(),
      document,
      TranslationJsonCanon::resolve_line_endings(line_endings, existing.as_deref()),
    )?;

    Ok(Self { bytes, existing })
  }

  /// Renders one source and writes it.
  ///
  /// # Errors
  ///
  /// Returns an error whenever [`Self::render`] or [`Self::write`] does.
  pub(crate) fn write_document(
    path: &Path,
    document: &TranslationJson,
    line_endings: Option<LineEndings>,
  ) -> XrfResult<bool> {
    Self::render(path, document, line_endings)?.write(path)
  }

  /// Returns whether writing would change the file.
  pub(crate) fn is_changed(&self) -> bool {
    self.existing.as_deref() != Some(self.bytes.as_slice())
  }

  /// Returns whether the file does not exist yet.
  pub(crate) fn is_new(&self) -> bool {
    self.existing.is_none()
  }

  /// Writes the rendered source and returns whether it did; a file that already holds these bytes is not touched, so
  /// its modification time stays.
  ///
  /// # Errors
  ///
  /// Returns an IO error when the file cannot be created or replaced.
  pub(crate) fn write(&self, path: &Path) -> XrfResult<bool> {
    if !self.is_changed() {
      return Ok(false);
    }

    if self.is_new() {
      StagedFile::write_creating_directories(path, &self.bytes)?;
    } else {
      StagedFile::write(path, &self.bytes)?;
    }

    Ok(true)
  }
}
