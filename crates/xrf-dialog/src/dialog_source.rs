use std::path::Path;

use xrf_error::{XrfError, XrfResult};
use xrf_text::XrayEncoding;
use xrf_xml::XmlEngineSource;

/// Decoded text of a dialog file, with the encoding and byte order mark needed to write it back.
pub(crate) struct DialogSource {
  pub byte_order_mark: Vec<u8>,
  pub encoding: XrayEncoding,
  pub text: String,
}

impl DialogSource {
  /// Reads a dialog file into text.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read, or its bytes are UTF-16 or do not decode as the encoding they
  /// claim.
  pub(crate) fn read(path: &Path) -> XrfResult<Self> {
    Self::decode(&xrf_fs::read(path)?)
  }

  /// Decodes the bytes of a dialog file.
  ///
  /// The encoding is the one the engine reads a config in ([`XmlEngineSource::find_encoding`]). It is kept for writing,
  /// since encoding with another would corrupt bytes no edit touched. The byte order mark is kept apart from the text,
  /// because encoding would drop it.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the bytes are UTF-16 or do not decode as the encoding they claim.
  pub(crate) fn decode(data: &[u8]) -> XrfResult<Self> {
    let encoding: XrayEncoding = XmlEngineSource::find_encoding(data)?;
    let (mark, body) = XmlEngineSource::split_byte_order_mark(data);

    Ok(Self {
      byte_order_mark: mark.to_vec(),
      encoding,
      text: encoding
        .decode_field(body)
        .map_err(|error| XrfError::invalid(error.to_string()))?,
    })
  }
}
