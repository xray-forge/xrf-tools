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
