use xrf_error::{XrfError, XrfResult};
use xrf_text::natural_cmp;
use xrf_xml::XmlEscape;

use crate::language::translation_code_page::TranslationCodePage;
use crate::language::translation_language::TranslationLanguage;
use crate::project::describe::translation_finding::TranslationFinding;
use crate::text::translation_json::TranslationJson;
use crate::xml::translation_line_limit::TranslationLineLimit;
use crate::xml::translation_table_entry::TranslationTableEntry;

/// Compiler of a multi-language source into one language's string table.
pub(crate) struct TranslationTableCompiler;

impl TranslationTableCompiler {
  /// Returns the table's bytes in the language's code page.
  ///
  /// A missing translation compiles to the id itself, which is also the engine's fallback.
  ///
  /// # Errors
  ///
  /// Returns an invalid error naming the entry when a value does not fit the language's code page, or its line is
  /// longer than the game's XML reader takes.
  pub(crate) fn compile(
    subject: &str,
    source: &TranslationJson,
    language: TranslationLanguage,
    is_sorted: bool,
  ) -> XrfResult<Vec<u8>> {
    for TranslationTableEntry { id, text } in Self::entries(source, language) {
      if let Some(UnencodableField { field, character }) = Self::find_unencodable(&id, &text, language) {
        return Err(XrfError::invalid(format!(
          "Translation '{subject}' entry '{id}' {field} cannot be encoded as {}: {}",
          language.get_encoding_label(),
          TranslationCodePage::describe(character),
        )));
      }
    }

    let rendered: String = Self::render(source, language, is_sorted);
    let bytes: Vec<u8> = language.get_encoding().encode(&rendered)?;

    if let Some(line) = TranslationLineLimit::find_overlong(&bytes).first() {
      return Err(XrfError::invalid(format!(
        "Translation '{subject}' entry '{}' would not load in '{language}': {}",
        Self::id_at_line(&rendered, line.number).unwrap_or_default(),
        TranslationLineLimit::describe(line.number, line.bytes.len())
      )));
    }

    Ok(bytes)
  }

  /// Returns a finding for everything [`Self::compile`] refuses in this language's table, and not only the first.
  pub(crate) fn inspect(
    subject: &str,
    source: &TranslationJson,
    language: TranslationLanguage,
  ) -> Vec<TranslationFinding> {
    let mut findings: Vec<TranslationFinding> = Vec::new();

    for TranslationTableEntry { id, text } in Self::entries(source, language) {
      if let Some(UnencodableField { field, character }) = Self::find_unencodable(&id, &text, language) {
        findings.push(TranslationFinding::new(
          "translations.unencodable",
          Some(subject.to_owned()),
          format!(
            "'{id}' {field} in '{language}' holds {}, which {} cannot write, so the game shows another character",
            TranslationCodePage::describe(character),
            language.get_encoding_label()
          ),
        ));
      }
    }

    let rendered: String = Self::render(source, language, false);
    // Lossy, because an unencodable character is already reported above and still takes bytes on its line.
    let bytes: Vec<u8> = language.get_encoding().encode_lossy(&rendered);

    for line in TranslationLineLimit::find_overlong(&bytes) {
      findings.push(TranslationFinding::new(
        "translations.overlong",
        Some(subject.to_owned()),
        format!(
          "'{}' in '{language}' would not load: its table's {}",
          Self::id_at_line(&rendered, line.number).unwrap_or_default(),
          TranslationLineLimit::describe(line.number, line.bytes.len())
        ),
      ));
    }

    findings
  }

  /// Renders the table as text, one `<string id="…">` with its `<text>` per entry, indented by two spaces and escaped
  /// by [`XmlEscape`].
  pub(crate) fn render(source: &TranslationJson, language: TranslationLanguage, is_sorted: bool) -> String {
    let mut entries: Vec<TranslationTableEntry> = Self::entries(source, language).collect();

    // The order of a formatted source.
    if is_sorted {
      entries.sort_by(|first, second| natural_cmp(&first.id, &second.id));
    }

    let mut rendered: String = format!(
      "<?xml version=\"1.0\" encoding=\"{}\" ?>\n\n<string_table>",
      language.get_encoding_label()
    );

    for TranslationTableEntry { id, text } in &entries {
      rendered.push_str("\n  <string id=\"");
      XmlEscape::push_attribute(&mut rendered, id);
      rendered.push_str("\">\n    <text>");
      XmlEscape::push_text(&mut rendered, text);
      rendered.push_str("</text>\n  </string>");
    }

    if !entries.is_empty() {
      rendered.push('\n');
    }

    rendered.push_str("</string_table>");
    rendered
  }

  /// Returns the id and text of every entry in this language's table.
  fn entries(source: &TranslationJson, language: TranslationLanguage) -> impl Iterator<Item = TranslationTableEntry> {
    let language_key: String = language.to_string();

    source.iter().map(move |(id, entry)| {
      let text: String = entry
        .get(&language_key)
        .and_then(Option::as_ref)
        .map_or_else(|| id.clone(), |variant| variant.to_single_line());

      TranslationTableEntry::new(id.clone(), text)
    })
  }

  /// Finds the first character of an entry the language's code page cannot hold.
  fn find_unencodable(id: &str, text: &str, language: TranslationLanguage) -> Option<UnencodableField> {
    [("id", id), ("text", text)].into_iter().find_map(|(field, value)| {
      TranslationCodePage::find_unencodable(value, language.get_encoding())
        .map(|character| UnencodableField { field, character })
    })
  }

  /// Finds the id of the entry on one line of a rendered table: the nearest `<string id="…">` at or above it.
  ///
  /// Works only on this compiler's own output, where text is escaped and cannot open an element.
  fn id_at_line(rendered: &str, number: usize) -> Option<String> {
    rendered
      .lines()
      .take(number)
      .collect::<Vec<&str>>()
      .into_iter()
      .rev()
      .find_map(|line| {
        line
          .trim_start()
          .strip_prefix("<string id=\"")
          .and_then(|rest| rest.split_once('"'))
          .map(|(id, _)| id.to_owned())
      })
  }
}

/// Character of an entry that its language's code page cannot hold, and the field it is in: `id` or `text`.
struct UnencodableField {
  field: &'static str,
  character: char,
}
