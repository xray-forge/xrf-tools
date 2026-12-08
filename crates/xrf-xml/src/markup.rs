/// The markup XML's byte scanners recognise before, or instead of, a parser: each spelling once, and the search they
/// share.
///
/// The scanners read undecoded or not-yet-parsable bytes (the declaration deciding the encoding, the include lines, the
/// nesting bound, the repaired copy), so they match these by hand rather than through the parser.
pub(crate) struct XmlMarkup;

impl XmlMarkup {
  pub(crate) const UTF8_BYTE_ORDER_MARK: &'static [u8] = &[0xEF, 0xBB, 0xBF];
  pub(crate) const COMMENT_START: &'static [u8] = b"<!--";
  pub(crate) const COMMENT_END: &'static [u8] = b"-->";
  pub(crate) const CDATA_START: &'static [u8] = b"<![CDATA[";
  pub(crate) const CDATA_END: &'static [u8] = b"]]>";
  pub(crate) const INSTRUCTION_START: &'static [u8] = b"<?";
  /// The end of a processing instruction, the XML declaration's too.
  pub(crate) const INSTRUCTION_END: &'static [u8] = b"?>";
  pub(crate) const DECLARATION_START: &'static [u8] = b"<?xml";

  /// Where `needle` first occurs in `haystack`.
  pub(crate) fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|window| window == needle)
  }

  /// Where `needle` first occurs in `bytes` at or after `from`, as an offset into `bytes`.
  pub(crate) fn find_from(bytes: &[u8], from: usize, needle: &[u8]) -> Option<usize> {
    Self::find(bytes.get(from..)?, needle).map(|offset| from + offset)
  }
}
