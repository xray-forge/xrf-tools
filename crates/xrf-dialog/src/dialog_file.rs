use std::path::Path;

use xrf_error::XrfResult;
use xrf_text::XrayEncoding;
use xrf_xml::{XmlElementSpan, XmlSourceDocument};

use crate::conversation::dialog::Dialog;
use crate::conversation::dialog_parse_issue::DialogParseIssue;
use crate::conversation::dialog_parse_issue_kind::DialogParseIssueKind;
use crate::dialog_source::DialogSource;

/// Dialog XML document with its decoded source.
///
/// Every range in the model is a byte offset into that source, so an edit can splice the text and keep the comments and
/// indentation around it.
#[derive(Debug)]
pub struct DialogFile {
  source: String,
  dialogs: Vec<Dialog>,
  issues: Vec<DialogParseIssue>,
  encoding: XrayEncoding,
  byte_order_mark: Vec<u8>,
}

impl DialogFile {
  /// Root element the engine reads dialogs from.
  const ROOT_ELEMENT: &'static str = "game_dialogs";

  /// Reads and parses a dialog file from disk.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read, its bytes do not decode, or the XML is more malformed than the
  /// engine accepts.
  pub fn read_from_path(path: &Path) -> XrfResult<Self> {
    Self::from_source(DialogSource::read(path)?)
  }

  /// Parses the bytes of a dialog file, such as an archive entry.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the bytes do not decode, or the XML is more malformed than the engine accepts.
  pub fn read_from_bytes(data: &[u8]) -> XrfResult<Self> {
    Self::from_source(DialogSource::decode(data)?)
  }

  /// Parses text decoded from `encoding`, which is not checked.
  ///
  /// The document has no byte order mark, so a rewrite of a file that had one would lose it.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the XML is more malformed than the engine accepts.
  pub fn parse(source: String, encoding: XrayEncoding) -> XrfResult<Self> {
    Self::from_source(DialogSource {
      byte_order_mark: Vec::new(),
      encoding,
      text: source,
    })
  }

  /// Returns the decoded text that every range in this document addresses.
  pub fn get_source(&self) -> &str {
    &self.source
  }

  /// Returns the dialogs in document order.
  pub fn get_dialogs(&self) -> &[Dialog] {
    &self.dialogs
  }

  /// Returns everything the parser read that the schema does not describe.
  pub fn get_issues(&self) -> &[DialogParseIssue] {
    &self.issues
  }

  /// Returns the encoding the source was decoded with, which a rewrite must use.
  pub fn get_encoding(&self) -> XrayEncoding {
    self.encoding
  }

  /// Returns the leading byte order mark, which a rewrite must put back.
  pub fn get_byte_order_mark(&self) -> &[u8] {
    &self.byte_order_mark
  }

  /// Finds the first dialog with this id; an id may repeat.
  pub fn find_dialog(&self, id: &str) -> Option<&Dialog> {
    self.dialogs.iter().find(|dialog| dialog.get_id() == id)
  }

  /// Counts the phrases of every dialog.
  pub fn sum_phrases(&self) -> usize {
    self.dialogs.iter().map(|dialog| dialog.get_phrases().len()).sum()
  }

  fn from_source(source: DialogSource) -> XrfResult<Self> {
    let document: XmlSourceDocument = XmlSourceDocument::parse(source.text)?;
    let mut issues: Vec<DialogParseIssue> = Vec::new();

    let root: &XmlElementSpan = document.get_root();

    // The engine reads only `game_dialogs`, but another root may still hold readable dialogs, so it is reported.
    if root.get_name() != Self::ROOT_ELEMENT {
      issues.push(DialogParseIssue::new(
        DialogParseIssueKind::UnknownElement,
        None,
        None,
        root.get_name().to_owned(),
        root.get_element_range().clone(),
      ));
    }

    let dialogs: Vec<Dialog> = root
      .children_named(Dialog::ELEMENT)
      .filter_map(|element| Dialog::read(element, &mut issues))
      .collect();

    Ok(Self {
      source: document.into_source(),
      dialogs,
      issues,
      encoding: source.encoding,
      byte_order_mark: source.byte_order_mark,
    })
  }
}
