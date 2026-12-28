use crate::ini_encoding::IniEncoding;
use crate::ini_repeated_key::IniRepeatedKey;

/// Conventions a file is read and written by, beyond `[section]` headers and `key = value` fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IniFormat {
  pub encoding: IniEncoding,
  /// Line end written after every line; reading accepts `\n` and `\r\n` alike.
  pub line_end: &'static str,
  /// Number of spaces written before every field.
  pub field_indent: usize,
  /// Width in characters that a key and a value are padded to; the line is then trimmed at the right.
  pub column_width: usize,
  /// Line written after every section's fields.
  pub section_end: Option<&'static str>,
  /// Whether a value with an open double quote continues on the next lines until it closes.
  pub is_multiline_quoted: bool,
  /// Handling of a key set twice in one section.
  pub repeated_key: IniRepeatedKey,
  /// Whether sections, and each section's fields, are written in `strcmp` order of their names.
  pub is_sorted: bool,
}

impl IniFormat {
  /// Plain INI file: UTF-8, `\n`, `key = value` in the order given, one line per value.
  pub const PLAIN: Self = Self {
    encoding: IniEncoding::Utf8,
    line_end: "\n",
    field_indent: 0,
    column_width: 0,
    section_end: None,
    is_multiline_quoted: false,
    repeated_key: IniRepeatedKey::Refused,
    is_sorted: false,
  };
}

impl Default for IniFormat {
  fn default() -> Self {
    Self::PLAIN
  }
}
