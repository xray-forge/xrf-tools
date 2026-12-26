use xrf_ltx::{Ltx, LtxDocument};

use crate::text::LtxFileText;

/// Reads a config's text as lines, with no project or resolution.
pub struct LtxTextReader {}

impl LtxTextReader {
  /// Splits a config into lines, placed by the parser so they match the lines findings point to.
  ///
  /// A config that does not parse returns its raw lines, with [`LtxFileText::is_normalized`] false.
  pub fn read(path: &str, contents: &str) -> LtxFileText {
    match Ltx::read_document_from_str_preserving_source(contents) {
      Ok(document) => LtxFileText {
        is_normalized: true,
        lines: Self::list_lines(&document, contents),
        path: String::from(path),
      },
      Err(_) => LtxFileText {
        is_normalized: false,
        lines: Self::split_lines(contents),
        path: String::from(path),
      },
    }
  }

  /// Returns the line count an editor shows: one more than the newlines, or zero for an empty file.
  ///
  /// [`str::lines`] would leave out the empty line after a final newline.
  fn count_lines(contents: &str) -> usize {
    if contents.is_empty() {
      0
    } else {
      contents.bytes().filter(|byte| *byte == b'\n').count() + 1
    }
  }

  /// Splits text that does not parse into raw lines, without the carriage returns of a CRLF file.
  fn split_lines(contents: &str) -> Vec<String> {
    if contents.is_empty() {
      return Vec::new();
    }

    contents
      .split('\n')
      .map(|line| String::from(line.strip_suffix('\r').unwrap_or(line)))
      .collect()
  }

  /// Places every statement on the line it was written on, leaving the gaps between them empty.
  fn list_lines(document: &LtxDocument, contents: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::with_capacity(Self::count_lines(contents));

    for (item, source) in document.get_items().iter().zip(document.get_source_lines()) {
      let line: usize = item.span.get_line();

      if line == 0 {
        continue;
      }

      if lines.len() < line {
        lines.resize(line, String::new());
      }

      lines[line - 1] = String::from(&**source);
    }

    // Blank lines at the end of a file have no statement to place them.
    lines.resize(lines.len().max(Self::count_lines(contents)), String::new());

    lines
  }
}
