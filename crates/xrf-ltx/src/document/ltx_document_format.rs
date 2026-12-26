use xrf_error::XrfResult;

use crate::document::{LtxDocument, LtxItemKind, LtxStatementWriter};
use crate::syntax::{LTX_LINE_SEPARATOR, ROOT_SECTION, find_value_change, new_value_change_error};

impl LtxDocument {
  /// Renders this document in canonical form: blank runs are dropped, and one blank line precedes every section header
  /// but the first.
  ///
  /// # Errors
  ///
  /// Returns an error naming the section and key when a value would not read back, such as one that leaves a quote
  /// open.
  pub fn to_formatted(&self) -> XrfResult<String> {
    let mut formatted: String = String::new();
    // `None` before the first header, where a value with an open quote is allowed.
    let mut section: Option<&str> = None;

    for item in &self.items {
      match &item.kind {
        LtxItemKind::Comment { text } => LtxStatementWriter::write_comment(&mut formatted, text),
        LtxItemKind::Include { path, comment } => {
          LtxStatementWriter::write_include(&mut formatted, path, comment.as_deref());
        }
        LtxItemKind::Section {
          comment,
          name,
          operation,
          parents,
        } => {
          section = Some(name);
          LtxStatementWriter::write_section_with_prefix(
            &mut formatted,
            operation.as_prefix(),
            name,
            parents,
            comment.as_deref(),
          );
        }
        LtxItemKind::Key {
          comment,
          name,
          operation,
          value,
        } => {
          if let Some(value) = value.as_deref()
            && let Some(change) = find_value_change(value, section.is_some())
          {
            return Err(new_value_change_error(section.unwrap_or(ROOT_SECTION), name, change));
          }

          LtxStatementWriter::write_key_value(
            &mut formatted,
            &format!("{}{name}", operation.as_prefix()),
            value.as_deref(),
            comment.as_deref(),
          );
        }
      }
    }

    if !formatted.ends_with(LTX_LINE_SEPARATOR) {
      formatted.push_str(LTX_LINE_SEPARATOR);
    }

    Ok(formatted)
  }
}
