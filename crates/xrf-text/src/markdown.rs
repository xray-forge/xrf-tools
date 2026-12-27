/// Escaping of plain text for a Markdown page.
pub struct Markdown;

impl Markdown {
  /// Escapes angle brackets in prose, except inside code spans.
  ///
  /// Help texts write a placeholder as `<name>`, which Markdown reads as an unclosed HTML tag: mdBook warns and drops
  /// it from the page. A code span shows the bracket as written, and would show an entity as its source.
  pub fn escape_prose(text: &str) -> String {
    let segments: Vec<&str> = text.split('`').collect();
    let last_index: usize = segments.len() - 1;

    segments
      .iter()
      .enumerate()
      .map(|(index, segment)| {
        let is_code: bool = index % 2 == 1 && index < last_index;

        if is_code {
          (*segment).to_owned()
        } else {
          segment.replace('<', "&lt;").replace('>', "&gt;")
        }
      })
      .collect::<Vec<String>>()
      .join("`")
  }

  /// Escapes the delimiters and line breaks of a table cell.
  pub fn escape_cell(text: &str) -> String {
    text.replace('|', "\\|").replace('\n', " ")
  }

  /// Escapes a table cell of prose, angle brackets included; a code cell shows them as written.
  pub fn escape_prose_cell(text: &str) -> String {
    Self::escape_prose(&Self::escape_cell(text))
  }
}

#[cfg(test)]
mod tests {
  use super::Markdown;

  #[test]
  fn escapes_brackets_outside_code_spans_and_the_delimiters_of_a_cell() {
    assert_eq!(
      Markdown::escape_prose("Writes `part#<n>.ogf` for each <part>"),
      "Writes `part#<n>.ogf` for each &lt;part&gt;"
    );
    // An unpaired backtick is text, and so is what follows it.
    assert_eq!(Markdown::escape_prose("a ` <b>"), "a ` &lt;b&gt;");
    assert_eq!(Markdown::escape_cell("on|off\n<x>"), "on\\|off <x>");
    assert_eq!(Markdown::escape_prose_cell("on|off\n<x>"), "on\\|off &lt;x&gt;");
  }
}
