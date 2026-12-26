use xrf_error::{XrfError, XrfResult};
use xrf_xml::{XmlElementSpan, XmlSourceDocument};

use crate::xml::decoded_translation::DecodedTranslation;
use crate::xml::translation_identity::TranslationIdentity;
use crate::xml::translation_table_entry::TranslationTableEntry;

/// Reader of string table entries, as tolerant as the engine's.
pub(crate) struct TranslationXmlReader;

impl TranslationXmlReader {
  /// Root element of a string table.
  pub(crate) const STRING_TABLE_ELEMENT: &str = "string_table";

  /// Element of one entry, keyed by its `id` attribute.
  pub(crate) const STRING_ELEMENT: &str = "string";

  /// Element with the text of an entry.
  pub(crate) const TEXT_ELEMENT: &str = "text";

  /// Reads the entries of a string table from a host path; bytes read through the VFS go to [`Self::parse`].
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read, its bytes do not decode, or the XML is more malformed than the
  /// engine accepts.
  #[cfg(test)]
  pub(crate) fn read(path: &std::path::Path) -> XrfResult<Vec<TranslationTableEntry>> {
    Self::parse_decoded(DecodedTranslation::read(path)?)
  }

  /// Parses the entries of a string table, decoding its bytes by the language in `identity`.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes do not decode, or the XML is more malformed than the engine accepts.
  pub(crate) fn parse(identity: TranslationIdentity<'_>, data: &[u8]) -> XrfResult<Vec<TranslationTableEntry>> {
    Self::parse_decoded(DecodedTranslation::decode(identity, data)?)
  }

  /// Parses the entries of a string table and refuses other XML, for which [`Self::parse`] returns an empty list.
  ///
  /// An import needs the difference: it would otherwise write an empty source for each unrelated XML in a language
  /// directory, such as the vanilla engine's marker file `openxray.xml`.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes do not decode, the XML is malformed, or its root is not `string_table`.
  pub(crate) fn parse_required(
    identity: TranslationIdentity<'_>,
    data: &[u8],
  ) -> XrfResult<Vec<TranslationTableEntry>> {
    let decoded: DecodedTranslation = DecodedTranslation::decode(identity, data)?;
    let document: XmlSourceDocument = XmlSourceDocument::parse(decoded.text)?;
    let root: &XmlElementSpan = document.get_root();

    if root.get_name() != Self::STRING_TABLE_ELEMENT {
      return Err(XrfError::invalid(format!(
        "Expected a '{}' document, found '{}'",
        Self::STRING_TABLE_ELEMENT,
        root.get_name()
      )));
    }

    Ok(Self::collect_entries(root))
  }

  /// Returns the entries of a decoded string table.
  fn parse_decoded(decoded: DecodedTranslation) -> XrfResult<Vec<TranslationTableEntry>> {
    let document: XmlSourceDocument = XmlSourceDocument::parse(decoded.text)?;

    Ok(Self::collect_entries(document.get_root()))
  }

  fn collect_entries(root: &XmlElementSpan) -> Vec<TranslationTableEntry> {
    root
      .children_named(Self::STRING_ELEMENT)
      .filter_map(|element| {
        let id: &str = element.find_attribute("id")?;
        // The engine also skips an entry without a text element, with a message.
        let text: &XmlElementSpan = element.find_child(Self::TEXT_ELEMENT)?;

        Some(TranslationTableEntry::new(id, text.get_text()))
      })
      .collect()
  }
}
