use std::cmp::Reverse;
use std::ops::Range;
use std::path::Path;

use xrf_collections::HashSet;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{StagedFile, format_path};
use xrf_text::XrayEncoding;
use xrf_xml::{XmlElementSpan, XmlEscape, XmlSourceDocument};

use crate::language::translation_code_page::TranslationCodePage;
use crate::text::translation_edit::TranslationEdit;
use crate::xml::decoded_translation::DecodedTranslation;
use crate::xml::translation_identity::TranslationIdentity;
use crate::xml::translation_line_limit::TranslationLineLimit;
use crate::xml::translation_xml_reader::TranslationXmlReader;
use crate::xml::xml_layout::XmlLayout;

/// Writer of edits into one string table, keeping every untouched byte.
pub(crate) struct TranslationXmlWriter;

impl TranslationXmlWriter {
  /// Applies edits to a string table on disk.
  ///
  /// The file is read again, because element ranges are valid only for the exact text they were parsed from, and the
  /// file may have changed since it was opened.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read or replaced, or whenever [`Self::render_edits`] does.
  pub(crate) fn apply_edits(path: &Path, edits: &[TranslationEdit]) -> XrfResult {
    if edits.is_empty() {
      return Ok(());
    }

    let existing: Vec<u8> = xrf_fs::read(path)?;

    Ok(StagedFile::write(path, &Self::render_edits(path, &existing, edits)?)?)
  }

  /// Returns the bytes of the string table `existing` with `edits` applied and every untouched byte kept.
  ///
  /// `path` is a host or logical path; its directory gives the language, and errors name it.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the encoding cannot hold a value, `existing` is not well-formed, or an edit leaves a
  /// line the game's XML reader refuses.
  pub(crate) fn render_edits(path: &Path, existing: &[u8], edits: &[TranslationEdit]) -> XrfResult<Vec<u8>> {
    let decoded: DecodedTranslation = DecodedTranslation::decode(TranslationIdentity::from_path(path), existing)?;
    let edited: String = Self::splice(path, decoded.text.clone(), edits, decoded.encoding)?;
    let written: Vec<u8> = decoded.encode(&edited)?;

    Self::ensure_loadable(path, existing, &written)?;

    Ok(written)
  }

  /// Applies the edits to the decoded text; it takes `source` by value, because element ranges address that exact
  /// string.
  pub(crate) fn splice(
    path: &Path,
    source: String,
    edits: &[TranslationEdit],
    encoding: XrayEncoding,
  ) -> XrfResult<String> {
    let document: XmlSourceDocument = XmlSourceDocument::parse(source)?;
    let source: &str = document.get_source();
    let root: &XmlElementSpan = document.get_root();
    let strings: Vec<&XmlElementSpan> = root.children_named(TranslationXmlReader::STRING_ELEMENT).collect();
    let layout: XmlLayout = XmlLayout::detect(source, &strings);

    let mut replacements: Vec<(Range<usize>, String)> = Vec::new();
    let mut appended: String = String::new();

    for edit in edits {
      match edit {
        TranslationEdit::Set { id, value } => {
          // A string table holds each value on one line, so several lines are joined with the literal `\n`.
          let text: String = value.to_single_line();

          Self::validate_encodable(path, encoding, id, "id", id)?;
          Self::validate_encodable(path, encoding, id, "text", &text)?;

          // The last occurrence is the one the engine uses.
          match Self::occurrences(&strings, id).last() {
            Some(element) => replacements.push((Self::text_content_range(path, element, id)?, XmlEscape::text(&text))),
            None => appended.push_str(&layout.render_entry(id, &text)),
          }
        }
        TranslationEdit::Remove { id } => {
          // Every occurrence, since a remaining duplicate would become the value the engine uses.
          for element in Self::occurrences(&strings, id) {
            replacements.push((
              XmlLayout::removal_range(source, element.get_element_range()),
              String::new(),
            ));
          }
        }
      }
    }

    if !appended.is_empty() {
      let at: usize = layout.insertion_offset(root, &strings);

      replacements.push((at..at, appended));
    }

    // Highest offset first, so a replacement does not shift the ranges still to come.
    replacements.sort_by_key(|(range, _)| Reverse(range.start));

    for pair in replacements.windows(2) {
      if pair[1].0.end > pair[0].0.start {
        return Err(XrfError::invalid(format!(
          "Translation edits for '{}' overlap in the same region",
          format_path(path)
        )));
      }
    }

    let mut edited: String = source.to_owned();

    for (range, value) in replacements {
      edited.replace_range(range, &value);
    }

    Ok(edited)
  }

  /// Refuses an edit that adds a line the game's XML reader refuses; a long line already in the file is allowed.
  fn ensure_loadable(path: &Path, existing: &[u8], written: &[u8]) -> XrfResult {
    let before: HashSet<&[u8]> = TranslationLineLimit::find_overlong(existing)
      .into_iter()
      .map(|line| line.bytes)
      .collect();

    match TranslationLineLimit::find_overlong(written)
      .into_iter()
      .find(|line| !before.contains(line.bytes))
    {
      Some(line) => Err(XrfError::invalid(format!(
        "Translation '{}' would not load: {}",
        format_path(path),
        TranslationLineLimit::describe(line.number, line.bytes.len())
      ))),
      None => Ok(()),
    }
  }

  fn occurrences<'a>(strings: &[&'a XmlElementSpan], id: &str) -> Vec<&'a XmlElementSpan> {
    strings
      .iter()
      .filter(|element| element.find_attribute("id") == Some(id))
      .copied()
      .collect()
  }

  fn text_content_range(path: &Path, element: &XmlElementSpan, id: &str) -> XrfResult<Range<usize>> {
    element
      .find_child(TranslationXmlReader::TEXT_ELEMENT)
      .and_then(|text| text.get_content_range().cloned())
      .ok_or_else(|| {
        XrfError::invalid(format!(
          "Translation '{}' entry '{id}' has no text element to edit",
          format_path(path)
        ))
      })
  }

  fn validate_encodable(path: &Path, encoding: XrayEncoding, id: &str, field: &str, value: &str) -> XrfResult {
    if let Some(character) = TranslationCodePage::find_unencodable(value, encoding) {
      return Err(XrfError::invalid(format!(
        "Translation '{}' entry '{id}' {field} cannot be encoded as {}: {}",
        format_path(path),
        encoding.name(),
        TranslationCodePage::describe(character),
      )));
    }

    Ok(())
  }
}
