use std::path::Path;

use xrf_error::XrfResult;
use xrf_text::XrayEncoding;
use xrf_xml::XmlEncoding;

use crate::language::translation_language::TranslationLanguage;

/// File and directory name of a string table, which give its language.
///
/// Names and not a path, because a logical path is `\`-separated and a host path may not be.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct TranslationIdentity<'a> {
  /// File name such as `st_dialogs.xml`, used only in messages.
  pub file_name: &'a str,
  /// Language directory, such as the `rus` of `text\rus\st_dialogs.xml`, or the language declared for an import.
  pub directory_name: Option<&'a str>,
}

impl<'a> TranslationIdentity<'a> {
  /// Reads both names from a host path.
  pub(crate) fn from_path(path: &'a Path) -> Self {
    Self {
      file_name: path.file_name().and_then(|name| name.to_str()).unwrap_or_default(),
      directory_name: path
        .parent()
        .and_then(|parent| parent.file_name())
        .and_then(|name| name.to_str()),
    }
  }

  /// Returns the language of the directory name, if it is a known one.
  pub(crate) fn get_language(&self) -> Option<TranslationLanguage> {
    self.directory_name.and_then(TranslationLanguage::from_directory_name)
  }

  /// Returns the code page of a string table's bytes, ignoring any byte order mark; reading and writing must both use
  /// it.
  ///
  /// A known language has the code page the game draws it with ([`TranslationLanguage::get_encoding`]), whatever the
  /// file declares: no engine reads the declaration, and Clear Sky's Polish tables declare Windows-1251 but hold
  /// Windows-1250. For another language the declaration decides, and without one the code page is Windows-1251.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when a file of an unknown language declares a code page without an encoder.
  pub(crate) fn resolve_encoding(&self, data: &[u8]) -> XrfResult<XrayEncoding> {
    let Some(language) = self.get_language() else {
      return Ok(XmlEncoding::find_declared(data)?.unwrap_or_else(|| TranslationLanguage::All.get_encoding()));
    };

    let encoding: XrayEncoding = language.get_encoding();

    if let Ok(Some(declared)) = XmlEncoding::find_declared(data)
      && declared != encoding
    {
      log::debug!(
        "Translation XML '{}' declares {}, read as {} as the game draws '{language}'",
        self.file_name,
        declared.name(),
        language.get_encoding_label(),
      );
    }

    Ok(encoding)
  }
}
