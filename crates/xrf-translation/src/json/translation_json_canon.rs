use xrf_error::{XrfError, XrfResult};
use xrf_text::{LineEndings, natural_cmp};

use crate::text::translation_json::TranslationJson;

/// Canonical form of a source: ids and languages in natural order, two-space indentation, a trailing newline, and the
/// file's own line endings unless a caller names others.
pub(crate) struct TranslationJsonCanon;

impl TranslationJsonCanon {
  /// Sorts ids and language keys into canonical order.
  pub(crate) fn sort(document: &mut TranslationJson) {
    document.sort_by(|left, _, right, _| natural_cmp(left, right));

    for entry in document.values_mut() {
      entry.sort_by(|left, _, right, _| natural_cmp(left, right));
    }
  }

  /// Renders a document as the bytes of a canonical source, without sorting it.
  ///
  /// # Errors
  ///
  /// Returns a serialization error when the document cannot be rendered as JSON.
  pub(crate) fn encode_document(
    subject: &str,
    document: &TranslationJson,
    line_endings: LineEndings,
  ) -> XrfResult<Vec<u8>> {
    let rendered: String = serde_json::to_string_pretty(document)
      .map_err(|error| XrfError::serialization(format!("Failed to serialize translation JSON '{subject}': {error}")))?;

    // Always ends with one newline, whatever the file had.
    Ok(line_endings.apply(&format!("{rendered}\n")).into_bytes())
  }

  /// Returns the line endings for a rewrite of `existing`: the requested ones, else the file's own, else LF.
  pub(crate) fn resolve_line_endings(requested: Option<LineEndings>, existing: Option<&[u8]>) -> LineEndings {
    requested
      .or_else(|| existing.and_then(LineEndings::detect))
      .unwrap_or(LineEndings::Lf)
  }
}
