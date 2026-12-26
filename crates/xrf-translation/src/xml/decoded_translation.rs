use xrf_error::{XrfError, XrfResult};
use xrf_text::XrayEncoding;

use crate::xml::translation_identity::TranslationIdentity;

/// Decoded text of a string table, with the encoding and byte order mark needed to write it back.
pub(crate) struct DecodedTranslation {
  pub byte_order_mark: Vec<u8>,
  pub encoding: XrayEncoding,
  pub text: String,
}

impl DecodedTranslation {
  /// Decodes the bytes of a string table.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the bytes are UTF-16 or do not decode as the encoding they resolve to.
  pub(crate) fn decode(identity: TranslationIdentity<'_>, data: &[u8]) -> XrfResult<Self> {
    let (mark, body) = Self::split_byte_order_mark(identity.file_name, data)?;

    // A byte order mark outranks the language and the declaration. It is kept apart from the text, because decoding
    // would drop it.
    let encoding: XrayEncoding = if mark.is_empty() {
      identity.resolve_encoding(body)?
    } else {
      XrayEncoding::UTF_8
    };

    Ok(Self {
      byte_order_mark: mark.to_vec(),
      encoding,
      text: encoding.decode_field(body)?,
    })
  }

  /// Reads and decodes a string table from a host path; bytes read through the VFS go to [`Self::decode`].
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read or its bytes do not decode.
  #[cfg(test)]
  pub(crate) fn read(path: &std::path::Path) -> XrfResult<Self> {
    Self::decode(TranslationIdentity::from_path(path), &xrf_fs::read(path)?)
  }

  /// Returns `text` in this table's encoding, after its byte order mark.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the encoding cannot hold a character of `text`.
  pub(crate) fn encode(&self, text: &str) -> XrfResult<Vec<u8>> {
    let mut written: Vec<u8> = self.byte_order_mark.clone();

    written.extend(self.encoding.encode(text)?);

    Ok(written)
  }

  /// Splits a leading byte order mark off the content.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for UTF-16, which would be mangled if decoded as a code page.
  fn split_byte_order_mark<'a>(subject: &str, data: &'a [u8]) -> XrfResult<(&'a [u8], &'a [u8])> {
    if data.starts_with(&[0xEF, 0xBB, 0xBF]) {
      return Ok(data.split_at(3));
    }

    if data.starts_with(&[0xFF, 0xFE]) || data.starts_with(&[0xFE, 0xFF]) {
      return Err(XrfError::invalid(format!(
        "Translation '{subject}' is UTF-16, which string tables cannot be written as"
      )));
    }

    Ok((&[], data))
  }
}
