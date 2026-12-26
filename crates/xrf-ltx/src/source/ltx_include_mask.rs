use crate::syntax::LTX_SYMBOL_INCLUDE_WILDCARD;

/// File name matching of a wildcard `#include` such as `w_*.ltx`.
pub struct LtxIncludeMask;

impl LtxIncludeMask {
  /// Returns whether a statement is a mask over a directory rather than one file's name.
  pub fn is_mask(statement: &str) -> bool {
    statement.contains(LTX_SYMBOL_INCLUDE_WILDCARD)
  }

  /// Returns whether a file name matches a `*` mask, both as encoded bytes.
  ///
  /// Bytes, because a Unix file name need not be valid Unicode and the engine would still load the file. Encoded names
  /// are self-synchronizing supersets of UTF-8, so a match never starts inside a multi-byte sequence.
  pub fn matches(file_name: &[u8], mask: &[u8]) -> bool {
    let wildcard: u8 = LTX_SYMBOL_INCLUDE_WILDCARD as u8;
    let mut remaining: &[u8] = file_name;
    let mut is_first_part: bool = true;

    for part in mask.split(|byte| *byte == wildcard).filter(|part| !part.is_empty()) {
      let Some(position) = Self::find(remaining, part) else {
        return false;
      };

      if is_first_part && mask.first() != Some(&wildcard) && position != 0 {
        return false;
      }

      remaining = &remaining[position + part.len()..];
      is_first_part = false;
    }

    mask.last() == Some(&wildcard) || remaining.is_empty()
  }

  /// Returns the offset of the first occurrence of `needle`, which must not be empty.
  fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|window| window == needle)
  }
}

#[cfg(test)]
mod tests {
  use crate::source::LtxIncludeMask;

  #[test]
  fn matches_a_mask_at_either_end_and_in_the_middle() {
    assert!(LtxIncludeMask::matches(b"w_ak74.ltx", b"w_*.ltx"));
    assert!(LtxIncludeMask::matches(b"w_.ltx", b"w_*.ltx"));
    assert!(LtxIncludeMask::matches(b"anything.ltx", b"*.ltx"));
    assert!(LtxIncludeMask::matches(b"w_ak74.ltx", b"w_*"));
    assert!(!LtxIncludeMask::matches(b"aw_ak74.ltx", b"w_*.ltx"));
    assert!(!LtxIncludeMask::matches(b"w_ak74.ltx.bak", b"w_*.ltx"));
  }

  #[test]
  fn matches_a_mask_over_bytes_that_are_not_valid_unicode() {
    // 0xFF cannot appear in UTF-8.
    let name: &[u8] = b"section_\xffbroken.ltx";

    assert!(LtxIncludeMask::matches(name, b"section_*.ltx"));
    assert!(LtxIncludeMask::matches(name, b"*broken*"));
    assert!(!LtxIncludeMask::matches(name, b"weapon_*.ltx"));
    assert!(!LtxIncludeMask::matches(name, b"section_*.xml"));
  }

  #[test]
  fn tells_a_mask_from_a_name() {
    assert!(LtxIncludeMask::is_mask("items\\w_*.ltx"));
    assert!(!LtxIncludeMask::is_mask("items\\w_ak74.ltx"));
  }
}
