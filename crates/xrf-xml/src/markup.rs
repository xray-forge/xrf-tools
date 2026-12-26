/// Markup that the byte scanners match by hand, and the search they share.
///
/// They read bytes a parser cannot take yet: the declaration that decides the encoding, the include lines, and the text
/// being repaired.
pub(crate) struct XmlMarkup;

impl XmlMarkup {
  pub(crate) const UTF8_BYTE_ORDER_MARK: &'static [u8] = &[0xEF, 0xBB, 0xBF];
  pub(crate) const COMMENT_START: &'static [u8] = b"<!--";
  pub(crate) const COMMENT_END: &'static [u8] = b"-->";
  /// End of a processing instruction, the XML declaration included.
  pub(crate) const INSTRUCTION_END: &'static [u8] = b"?>";
  pub(crate) const DECLARATION_START: &'static [u8] = b"<?xml";

  /// Returns the position of the first `needle` in `haystack`.
  pub(crate) fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|window| window == needle)
  }

  /// Returns the position in `bytes` of the first `needle` at or after `from`.
  pub(crate) fn find_from(bytes: &[u8], from: usize, needle: &[u8]) -> Option<usize> {
    Self::find(bytes.get(from..)?, needle).map(|offset| from + offset)
  }
}
