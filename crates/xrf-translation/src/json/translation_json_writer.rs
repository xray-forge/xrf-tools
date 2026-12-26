use std::path::Path;

use xrf_error::XrfResult;

use crate::json::translation_json_canon::TranslationJsonCanon;
use crate::json::translation_json_reader::TranslationJsonReader;
use crate::json::translation_json_render::TranslationJsonRender;
use crate::text::translation_edit::TranslationEdit;
use crate::text::translation_json::TranslationJson;

/// Writer of one language's edits into a multi-language source.
pub(crate) struct TranslationJsonWriter;

impl TranslationJsonWriter {
  /// Applies edits to one language of a source on disk.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read, rendered or replaced.
  pub(crate) fn apply_edits(path: &Path, language: &str, edits: &[TranslationEdit]) -> XrfResult {
    let mut parsed: TranslationJson = TranslationJsonReader::read(path)?;

    Self::edit(&mut parsed, language, edits);

    // Not sorted: an edit keeps the file's order, and only the formatter reorders it.
    TranslationJsonRender::write_document(path, &parsed, None)?;

    Ok(())
  }

  /// Returns the bytes of the source `existing` with one language's edits applied, in the shape and line endings
  /// [`Self::apply_edits`] writes.
  ///
  /// # Errors
  ///
  /// Returns an error when `existing` is not a translation source, or the edited document cannot be rendered.
  pub(crate) fn render_edits(
    subject: &str,
    existing: &[u8],
    language: &str,
    edits: &[TranslationEdit],
  ) -> XrfResult<Vec<u8>> {
    let mut parsed: TranslationJson = TranslationJsonReader::parse(subject, existing)?;

    Self::edit(&mut parsed, language, edits);

    TranslationJsonCanon::encode_document(
      subject,
      &parsed,
      TranslationJsonCanon::resolve_line_endings(None, Some(existing)),
    )
  }

  fn edit(parsed: &mut TranslationJson, language: &str, edits: &[TranslationEdit]) {
    for edit in edits {
      match edit {
        TranslationEdit::Set { id, value } => {
          // Stored as given, because only a JSON source can hold a multi-line value as an array.
          parsed
            .entry(id.clone())
            .or_default()
            .insert(language.to_owned(), Some(value.clone()));
        }
        TranslationEdit::Remove { id } => {
          // Removes one language only, as removing an entry from an XML file does.
          if let Some(entry) = parsed.get_mut(id) {
            entry.shift_remove(language);

            if entry.is_empty() {
              parsed.shift_remove(id);
            }
          }
        }
      }
    }
  }
}
