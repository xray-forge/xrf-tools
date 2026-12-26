use serde::{Deserialize, Serialize};
use xrf_collections::OrderedMap;
use xrf_error::XrfResult;
use xrf_text::XrayEncoding;
use xrf_vfs::XrayRoots;
use xrf_xml::{XmlEncoding, XmlEscape};

use crate::language::translation_code_page::TranslationCodePage;
use crate::project::describe::translation_file::TranslationFile;
use crate::project::describe::translation_finding::TranslationFinding;
use crate::project::describe::translation_project_mode::TranslationProjectMode;
use crate::project::describe::translation_source::TranslationSource;
use crate::xml::translation_line_limit::TranslationLineLimit;

/// Opened translations root in either layout.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct TranslationProjectDescriptor {
  pub mode: TranslationProjectMode,
  /// Roots the project was opened over.
  pub roots: XrayRoots,
  /// Logical prefix the string tables were read from.
  pub prefix: String,
  /// Languages of the root, in discovery order.
  pub languages: Vec<String>,
  /// Code page each language is written in, which limits its characters.
  ///
  /// A language XRF builds has the code page the game draws it with; another has the one its own files declare.
  #[cfg_attr(feature = "typescript-bindings", specta(type = xrf_collections::HashMap<String, String>))]
  pub encodings: OrderedMap<String, String>,
  /// Whether every file is loose, so all edits can be saved. A source without a physical path is the read-only one.
  pub is_editable: bool,
  /// Files by the logical name the layout groups them under.
  #[cfg_attr(feature = "typescript-bindings", specta(type = xrf_collections::HashMap<String, TranslationFile>))]
  pub files: OrderedMap<String, TranslationFile>,
  pub findings: Vec<TranslationFinding>,
}

impl TranslationProjectDescriptor {
  /// Bytes beside the text on a string table's line: the build's `    <text>` and `</text>`.
  ///
  /// A shipped table indented with tabs uses a byte or two less, so a text that passes fits there too.
  const TEXT_LINE_OVERHEAD: usize = 17;

  /// Sets `is_editable` from the sources, once all of them are read.
  pub(crate) fn finalize_editable(&mut self) {
    self.is_editable = !self.files.is_empty() && self.files.values().all(TranslationFile::is_editable);
  }

  /// Finds the source of one language's copy of a file.
  pub fn find_source(&self, file: &str, language: &str) -> Option<&TranslationSource> {
    self.files.get(file)?.sources.get(language)
  }

  /// Returns the reason `text` cannot be written in a language, or `None` when it can: a character the language's code
  /// page lacks, or a text too long for one line of a string table.
  ///
  /// A language without a code page in `encodings` is not checked.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the language's code page has no encoder.
  pub fn find_unwritable(&self, language: &str, text: &str) -> XrfResult<Option<String>> {
    let Some(label) = self.encodings.get(language) else {
      return Ok(None);
    };

    let encoding: XrayEncoding = XmlEncoding::from_label(label)?;

    if let Some(character) = TranslationCodePage::find_unencodable(text, encoding) {
      return Ok(Some(format!(
        "{} cannot be written in {language}",
        TranslationCodePage::describe(character)
      )));
    }

    let length: usize = encoding.encode_lossy(&XmlEscape::text(text)).len() + Self::TEXT_LINE_OVERHEAD;

    if length > TranslationLineLimit::MAX_BYTES {
      return Ok(Some(format!(
        "The text is {length} bytes on its line, past the {} the game's XML reader takes",
        TranslationLineLimit::MAX_BYTES
      )));
    }

    Ok(None)
  }
}
