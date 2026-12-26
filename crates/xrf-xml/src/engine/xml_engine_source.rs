use xrf_error::{XrfError, XrfResult};
use xrf_text::XrayEncoding;

use crate::decode::{XmlEncoding, XmlIncludes};
use crate::markup::XmlMarkup;
use crate::source::XmlSourceDocument;

/// XML of a game tree, read as the engine's loader does (`xrCore/XML/XMLDocument.cpp`): includes spliced in, decoded as
/// gameplay configs are, and parsed past the comment banners and bare ampersands the engine accepts.
pub struct XmlEngineSource;

impl XmlEngineSource {
  /// Logical directory the engine opens includes under, `$game_config$`.
  const INCLUDES_DIRECTORY: &'static str = "configs";

  const UTF16_BYTE_ORDER_MARKS: [&'static [u8]; 2] = [&[0xFF, 0xFE], &[0xFE, 0xFF]];

  /// Returns the logical path of an include name: `gameplay\x.xml` is `configs\gameplay\x.xml`.
  pub fn resolve_include(name: &str) -> String {
    format!("{}\\{name}", Self::INCLUDES_DIRECTORY)
  }

  /// Returns the logical path of every file the documents include, as [`Self::resolve_include`] gives it.
  ///
  /// Skips a document whose encoding [`Self::find_encoding`] refuses; [`Self::parse`] reports it.
  pub fn list_included<'a>(sources: impl IntoIterator<Item = &'a [u8]>) -> Vec<String> {
    sources
      .into_iter()
      .flat_map(|source| {
        Self::find_encoding(source)
          .map(|encoding| XmlIncludes::list(source, encoding))
          .unwrap_or_default()
      })
      .map(|name| Self::resolve_include(&name))
      .collect()
  }

  /// Reads one document, splicing in its includes through `read`, which maps a logical path to its bytes.
  ///
  /// Include names and the result are decoded in the encoding [`Self::find_encoding`] finds.
  ///
  /// # Errors
  ///
  /// Returns an error for what [`Self::find_encoding`], [`XmlIncludes::expand`], `read`, [`Self::decode`] or
  /// [`XmlSourceDocument::parse`] refuse.
  pub fn parse(source: &[u8], read: &mut dyn FnMut(&str) -> XrfResult<Vec<u8>>) -> XrfResult<XmlSourceDocument> {
    let encoding: XrayEncoding = Self::find_encoding(source)?;
    let expanded: Vec<u8> = XmlIncludes::expand(source, encoding, &mut |name| read(&Self::resolve_include(name)))?;

    XmlSourceDocument::parse(Self::decode_as(&expanded, encoding)?)
  }

  /// Returns the encoding of a config's bytes: UTF-8 for its byte order mark, then the declared one, then Windows-1251,
  /// which the engine assumes for gameplay configs.
  ///
  /// The mark outranks the declaration because shipped files contradict themselves: some UTF-8 marked files declare
  /// windows-1251.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for UTF-16, which decoding as a code page would silently mangle, and for a declaration
  /// naming an unsupported encoding.
  pub fn find_encoding(data: &[u8]) -> XrfResult<XrayEncoding> {
    if Self::UTF16_BYTE_ORDER_MARKS.iter().any(|mark| data.starts_with(mark)) {
      return Err(XrfError::invalid(
        "XML is UTF-16, which gameplay configs cannot be written as",
      ));
    }

    if data.starts_with(XmlMarkup::UTF8_BYTE_ORDER_MARK) {
      return Ok(XrayEncoding::UTF_8);
    }

    Ok(XmlEncoding::find_declared(data)?.unwrap_or(XrayEncoding::WINDOWS_1251))
  }

  /// Splits a leading UTF-8 byte order mark off a config's bytes, so a rewrite can put it back.
  pub fn split_byte_order_mark(data: &[u8]) -> (&[u8], &[u8]) {
    match data.strip_prefix(XmlMarkup::UTF8_BYTE_ORDER_MARK) {
      Some(body) => data.split_at(data.len() - body.len()),
      None => (&[], data),
    }
  }

  /// Decodes a config's bytes in the encoding [`Self::find_encoding`] finds, without the byte order mark.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for what [`Self::find_encoding`] refuses, or for bytes that do not decode.
  pub fn decode(data: &[u8]) -> XrfResult<String> {
    Self::decode_as(data, Self::find_encoding(data)?)
  }

  /// Decodes a config's bytes in `encoding`, without the byte order mark.
  fn decode_as(data: &[u8], encoding: XrayEncoding) -> XrfResult<String> {
    let (_, body) = Self::split_byte_order_mark(data);

    // Not converted through `From<io::Error>`: that reports an IO failure, as if the file had not been read, while
    // bytes that do not decode are a defect of the document.
    encoding
      .decode_field(body)
      .map_err(|error| XrfError::invalid(error.to_string()))
  }
}

#[cfg(test)]
mod tests;
