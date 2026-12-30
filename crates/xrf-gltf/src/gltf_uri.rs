use std::fmt::Write;

/// Writes a relative path with `/` or `\` separators as a URI.
///
/// Every byte other than an ASCII letter, a digit, `-`, `.`, `_`, `~` and the separator is percent-encoded.
pub fn format_uri(path: &str) -> String {
  let mut uri: String = String::with_capacity(path.len());

  for byte in path.bytes() {
    match byte {
      b'/' | b'\\' => uri.push('/'),
      b'-' | b'.' | b'_' | b'~' => uri.push(char::from(byte)),
      _ if byte.is_ascii_alphanumeric() => uri.push(char::from(byte)),
      _ => write!(uri, "%{byte:02X}").expect("a string takes any text"),
    }
  }

  uri
}

/// Reads the path that a URI of a glTF file is, or returns `None` for data in it, an address or an absolute path, encoded
/// or not.
pub fn parse_uri(uri: &str) -> Option<String> {
  if uri.contains([':', '?', '#']) {
    return None;
  }

  let mut path: Vec<u8> = Vec::with_capacity(uri.len());
  let mut bytes = uri.bytes();

  while let Some(byte) = bytes.next() {
    path.push(match byte {
      b'%' => {
        let mut read_digit = || char::from(bytes.next()?).to_digit(16);

        (read_digit()? * 16 + read_digit()?) as u8
      }
      byte => byte,
    });
  }

  // Whatever joins the path to a directory reads it decoded, so that is what has to be relative.
  String::from_utf8(path)
    .ok()
    .filter(|it| !it.is_empty() && !it.starts_with(['/', '\\']) && !it.contains(':'))
}
