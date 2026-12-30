use xrf_error::{XrfError, XrfResult};

use crate::document::{LtxDocument, LtxItemKind, LtxStatementWriter};
use crate::syntax::{
  LTX_LINE_SEPARATOR, LTX_SYMBOL_INCLUDE, LTX_SYMBOL_SECTION_OPEN, ROOT_SECTION, find_value_change,
  new_value_change_error,
};

impl LtxDocument {
  /// Checks that `formatted`, the rendering of `source`, keeps the text of every line, whitespace and
  /// [`Self::get_rewritten_signs`] aside.
  ///
  /// # Errors
  ///
  /// Returns an error naming the first line that would change.
  pub(crate) fn ensure_text_kept(source: &str, formatted: &str) -> XrfResult {
    // A statement is one line on both sides, and only blank lines come and go. A lone `\r` ends a line without starting
    // a new number, as in the parser.
    let written = source
      .split('\n')
      .zip(1_usize..)
      .flat_map(|(line, number)| line.split('\r').map(move |part| (part.trim(), number)))
      .filter(|(line, _)| !line.is_empty());
    let mut rendered = formatted.split(LTX_LINE_SEPARATOR).filter(|line| !line.is_empty());

    for (line, number) in written {
      let result: &str = rendered.next().unwrap_or_default();

      if line == result {
        continue;
      }

      let signs: &[char] = Self::get_rewritten_signs(result);
      let is_text = |char: &char| !char.is_whitespace() && !signs.contains(char);

      if !line.chars().filter(is_text).eq(result.chars().filter(is_text)) {
        return Err(XrfError::invalid(format!(
          "Formatting would change the text of line {number} from '{line}' to '{result}'"
        )));
      }
    }

    Ok(())
  }

  /// Returns the signs that formatting adds, drops or replaces in a statement rendered as `line`: comment markers, and
  /// the brackets and closing quote of an include or the separators of a header's parents.
  fn get_rewritten_signs(line: &str) -> &'static [char] {
    if line.starts_with(LTX_SYMBOL_INCLUDE) {
      &[';', '/', '(', ')', '"']
    } else if line.trim_start_matches(['!', '@']).starts_with(LTX_SYMBOL_SECTION_OPEN) {
      &[';', '/', ',', ':']
    } else {
      &[';', '/']
    }
  }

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
