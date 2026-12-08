use std::borrow::Cow;
use std::fmt::{Debug, Formatter, Result as FmtResult};
use std::io;
use std::io::{ErrorKind, Read};

use encoding_rs::{Encoding, UTF_8, WINDOWS_1250, WINDOWS_1251, WINDOWS_1252};

/// A text encoding a format names, never one guessed from the bytes.
///
/// Decoding and encoding refuse rather than substitute a byte or character the encoding cannot hold, unless the method
/// says it is lossy.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct XrayEncoding(&'static Encoding);

impl XrayEncoding {
  /// The Windows-1250 code page.
  pub const WINDOWS_1250: Self = Self(WINDOWS_1250);
  /// The Windows-1251 code page, the encoding game text is written in.
  pub const WINDOWS_1251: Self = Self(WINDOWS_1251);
  /// The Windows-1252 code page.
  pub const WINDOWS_1252: Self = Self(WINDOWS_1252);
  /// UTF-8, for text a format declares as Unicode.
  pub const UTF_8: Self = Self(UTF_8);

  /// The encoding's canonical name, as `windows-1251`.
  pub fn name(self) -> &'static str {
    self.0.name()
  }

  /// Decodes a document's `bytes`, honouring and removing a byte order mark the way a text editor saving a whole file
  /// leaves one; [`Self::decode_field`] reads a string inside a binary format.
  pub fn decode(self, bytes: &[u8]) -> io::Result<String> {
    let (cow, _, had_errors) = self.0.decode(bytes);

    if had_errors {
      Err(self.new_decode_error(bytes.len()))
    } else {
      Ok(cow.into_owned())
    }
  }

  /// Decodes a string a binary format stores, a chunk's name or a fixed-length field, as this encoding throughout.
  ///
  /// No byte order mark is looked for: such a string is never a document, so in Windows-1251 `EF BB BF` is «п»ї» and
  /// `FF FE` is «яю», and reading either as a mark would lose bytes a writer cannot put back.
  pub fn decode_field(self, bytes: &[u8]) -> io::Result<String> {
    // ASCII is the same text in every encoding this type names, and most fields are ASCII names.
    if bytes.is_ascii() {
      return String::from_utf8(bytes.to_vec()).map_err(|error| io::Error::new(ErrorKind::InvalidData, error));
    }

    let (cow, had_errors) = self.0.decode_without_bom_handling(bytes);

    if had_errors {
      Err(self.new_decode_error(bytes.len()))
    } else {
      Ok(cow.into_owned())
    }
  }

  /// Decodes a stored string as [`Self::decode_field`] does, borrowing `bytes` when they already are the text, as ASCII
  /// is in every encoding this type names: for a caller that keeps the text in its own allocation, such as an
  /// `Arc<str>`, so it is copied once.
  pub fn decode_field_borrowed(self, bytes: &[u8]) -> io::Result<Cow<'_, str>> {
    let (cow, had_errors) = self.0.decode_without_bom_handling(bytes);

    if had_errors {
      Err(self.new_decode_error(bytes.len()))
    } else {
      Ok(cow)
    }
  }

  /// Reads everything `reader` holds and decodes it as [`Self::decode`] does, keeping the buffer as the string when its
  /// bytes already are that text, as ASCII is in every code page.
  pub fn read_to_string<R: Read>(self, reader: &mut R) -> io::Result<String> {
    let mut bytes: Vec<u8> = Vec::new();

    reader.read_to_end(&mut bytes)?;

    let (cow, _, had_errors) = self.0.decode(&bytes);

    if had_errors {
      return Err(self.new_decode_error(bytes.len()));
    }

    // A byte order mark makes a borrowed decode shorter than the buffer, so only an equal length is the buffer itself.
    let decoded: Option<String> = match cow {
      Cow::Borrowed(text) if text.len() == bytes.len() => None,
      cow => Some(cow.into_owned()),
    };

    match decoded {
      Some(decoded) => Ok(decoded),
      None => String::from_utf8(bytes).map_err(|error| io::Error::new(ErrorKind::InvalidData, error)),
    }
  }

  /// Encodes `text`.
  pub fn encode(self, text: &str) -> io::Result<Vec<u8>> {
    self.encode_borrowed(text).map(Cow::into_owned)
  }

  /// Encodes `text` as [`Self::encode`] does, lending the string's own bytes when they already are the encoding, as
  /// ASCII is in every code page: for a caller that writes or measures the bytes and keeps none.
  pub fn encode_borrowed(self, text: &str) -> io::Result<Cow<'_, [u8]>> {
    let (transformed, _, had_errors) = self.0.encode(text);

    if had_errors {
      Err(self.new_encode_error(text.len()))
    } else {
      Ok(transformed)
    }
  }

  /// Encodes `text` as [`Self::encode`] does, handing back the string's own buffer when its bytes already are the
  /// encoding, as ASCII is in every code page.
  pub fn encode_owned(self, text: String) -> io::Result<Vec<u8>> {
    let (transformed, _, had_errors) = self.0.encode(&text);

    if had_errors {
      return Err(self.new_encode_error(text.len()));
    }

    let encoded: Option<Vec<u8>> = match transformed {
      Cow::Borrowed(_) => None,
      Cow::Owned(value) => Some(value),
    };

    Ok(encoded.unwrap_or_else(|| text.into_bytes()))
  }

  /// Encodes `text`, writing a character the encoding cannot hold as an HTML numeric character reference.
  pub fn encode_lossy(self, text: &str) -> Vec<u8> {
    self.0.encode(text).0.into_owned()
  }

  /// Whether the encoding holds every character of `text`.
  pub fn can_encode(self, text: &str) -> bool {
    !self.0.encode(text).2
  }

  fn new_decode_error(self, length: usize) -> io::Error {
    io::Error::new(
      ErrorKind::InvalidData,
      format!("Failed to decode buffer data with {self:?} encoding, {length} bytes"),
    )
  }

  fn new_encode_error(self, byte_length: usize) -> io::Error {
    io::Error::new(
      ErrorKind::InvalidData,
      format!("Failed to encode string with {self:?} encoding, {byte_length} bytes"),
    )
  }
}

impl Debug for XrayEncoding {
  /// As `encoding_rs` writes it, `Encoding { windows-1251 }`, which refusals name.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
    Debug::fmt(self.0, formatter)
  }
}

#[cfg(test)]
mod tests {
  use super::XrayEncoding;

  const W1251: XrayEncoding = XrayEncoding::WINDOWS_1251;

  #[test]
  fn encoding_owned_text_keeps_ascii_text_as_it_is_and_encodes_the_rest() {
    let ascii: String = String::from("[section]\r\nkey = value\r\n");
    let address: *const u8 = ascii.as_ptr();
    let encoded: Vec<u8> = W1251.encode_owned(ascii.clone()).expect("ASCII encodes");

    assert_eq!(encoded, ascii.as_bytes());
    assert_ne!(encoded.as_ptr(), address, "the clone handed over, not the original");

    let handed: Vec<u8> = W1251.encode_owned(ascii).expect("ASCII encodes");

    assert_eq!(handed.as_ptr(), address, "ASCII text to come back in its own buffer");

    for text in ["мова = Жовтий\r\n", "a\u{0451}b"] {
      assert_eq!(
        W1251
          .encode_owned(String::from(text))
          .expect("Windows-1251 text encodes"),
        W1251.encode(text).expect("Windows-1251 text encodes")
      );
    }

    assert_eq!(
      W1251.encode_owned(String::from("åäö")).unwrap_err().to_string(),
      W1251.encode("åäö").unwrap_err().to_string()
    );
  }

  #[test]
  fn reading_decodes_as_the_slice_reader_does() {
    for bytes in [
      &b"[section]\r\nkey = value\r\n"[..],
      &[0xec, 0xee, 0xe2, 0xe0, b' ', b'=', b' ', 0xc6][..],
      &[0xef, 0xbb, 0xbf, b'a', b'b'][..],
      &[0xef, 0xbb, 0xbf, 0xd0, 0x96][..],
      &[0xff, 0xfe, b'a', 0x00][..],
      &[][..],
    ] {
      assert_eq!(
        W1251.read_to_string(&mut &bytes[..]).expect("decodes"),
        W1251.decode(bytes).expect("decodes"),
        "{bytes:?}"
      );
    }

    assert!(W1251.read_to_string(&mut &[0xef, 0xbb, 0xbf, 0xff][..]).is_err());
    assert!(W1251.decode(&[0xef, 0xbb, 0xbf, 0xff]).is_err());
  }

  #[test]
  fn a_field_opening_on_byte_order_mark_bytes_reads_as_its_letters() {
    for bytes in [
      &[0xef, 0xbb, 0xbf, b'a'][..],
      &[0xff, 0xfe, b'a'][..],
      &[0xfe, 0xff, b'a', b'b'][..],
    ] {
      let value: String = W1251.decode_field(bytes).expect("every byte is Windows-1251");

      assert_eq!(W1251.encode(&value).expect("encodes"), bytes, "{value}");
    }

    assert_eq!(W1251.decode_field(&[0xef, 0xbb, 0xbf, b'a']).expect("decodes"), "п»їa");
  }

  #[test]
  fn a_document_honours_a_byte_order_mark() {
    // A text editor saving a whole LTX may leave one.
    assert_eq!(W1251.decode(&[0xef, 0xbb, 0xbf, b'a']).expect("decodes"), "a");
  }

  #[test]
  fn lossy_encoding_writes_what_the_code_page_lacks_as_a_reference() {
    assert!(W1251.can_encode("мова"));
    assert!(!W1251.can_encode("å"));
    assert_eq!(W1251.encode_lossy("aå"), b"a&#229;");
  }

  #[test]
  fn refusals_name_the_encoding_as_encoding_rs_writes_it() {
    assert_eq!(format!("{W1251:?}"), format!("{:?}", encoding_rs::WINDOWS_1251));
    assert_eq!(W1251.name(), "windows-1251");
  }
}
