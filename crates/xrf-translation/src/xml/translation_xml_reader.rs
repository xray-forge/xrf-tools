use xrf_error::{XrfError, XrfResult};
use xrf_xml::{XmlElementSpan, XmlSourceDocument};

use crate::xml::decoded_translation::DecodedTranslation;
use crate::xml::translation_identity::TranslationIdentity;
use crate::xml::translation_table_entry::TranslationTableEntry;

/// Reads string tables into their entries, tolerating whatever the engine tolerates.
pub(crate) struct TranslationXmlReader;

impl TranslationXmlReader {
  /// The root element every string table has.
  pub(crate) const STRING_TABLE_ELEMENT: &str = "string_table";

  /// The element one entry is, keyed by its `id` attribute.
  pub(crate) const STRING_ELEMENT: &str = "string";

  /// The element inside an entry holding its text.
  pub(crate) const TEXT_ELEMENT: &str = "text";

  /// Read one string table off disk into its entries.
  ///
  /// For a caller holding one file and no mounted roots; everything reading a tree goes through the VFS and calls
  /// [`Self::parse`] with the bytes it already has.
  ///
  /// # Errors
  ///
  /// Returns an IO error when the file cannot be read, an invalid error when its bytes do not decode, and a parsing
  /// error when the document is malformed beyond what the engine accepts.
  #[cfg(test)]
  pub(crate) fn read(path: &std::path::Path) -> XrfResult<Vec<TranslationTableEntry>> {
    Self::parse_decoded(DecodedTranslation::read(path)?)
  }

  /// Parse a string table already in hand, such as an entry read out of an archive.
  ///
  /// The identity is what says which language the bytes are written in, and is the whole reason this takes two
  /// arguments: a `\`-separated logical path is not a host path, so the names are supplied rather than derived here.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the bytes do not decode, and when the document is malformed beyond what the engine
  /// accepts.
  pub(crate) fn parse(identity: TranslationIdentity<'_>, data: &[u8]) -> XrfResult<Vec<TranslationTableEntry>> {
    Self::parse_decoded(DecodedTranslation::decode(identity, data)?)
  }

  /// Parse a string table, refusing a document that is not one.
  ///
  /// The tolerant readers answer an empty list for any well-formed XML, because a root element they do not recognise
  /// simply has no `string` children. That is right for a tree walk, which wants one bad file to cost its own strings —
  /// but an importer writing a JSON file per input needs to tell "this table is empty" from "this is not a table", or
  /// it writes `{}` for every unrelated XML that happens to sit in a language directory, the vanilla engine's own
  /// marker file `openxray.xml` included.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the bytes do not decode, when the document is malformed, and when its root is not
  /// `string_table`.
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

  /// Pull the entries out of a decoded string table.
  fn parse_decoded(decoded: DecodedTranslation) -> XrfResult<Vec<TranslationTableEntry>> {
    let document: XmlSourceDocument = XmlSourceDocument::parse(decoded.text)?;

    Ok(Self::collect_entries(document.get_root()))
  }

  fn collect_entries(root: &XmlElementSpan) -> Vec<TranslationTableEntry> {
    root
      .children_named(Self::STRING_ELEMENT)
      .filter_map(|element| {
        let id: &str = element.find_attribute("id")?;
        // An entry with no text element is skipped by the engine too, with a message.
        let text: &XmlElementSpan = element.find_child(Self::TEXT_ELEMENT)?;

        Some(TranslationTableEntry::new(id, text.get_text()))
      })
      .collect()
  }
}
