use xrf_text::Wildcard;

use crate::syntax::LTX_SYMBOL_INCLUDE_WILDCARD;

/// File name matching of a wildcard `#include` such as `w_*.ltx`.
pub struct LtxIncludeMask;

impl LtxIncludeMask {
  /// Returns whether a statement is a mask over a directory rather than one file's name.
  pub fn is_mask(statement: &str) -> bool {
    statement.contains(LTX_SYMBOL_INCLUDE_WILDCARD)
  }

  /// Returns whether a file name matches a mask as the engine matches them, both as encoded bytes.
  ///
  /// Bytes, because a Unix file name need not be valid Unicode and the engine would still load the file.
  pub fn matches(file_name: &[u8], mask: &[u8]) -> bool {
    Wildcard::matches(file_name, mask)
  }
}

#[cfg(test)]
mod tests {
  use crate::source::LtxIncludeMask;

  #[test]
  fn matches_a_name_that_repeats_the_end_of_the_mask() {
    assert!(LtxIncludeMask::matches(b"w_a.ltx.ltx", b"w_*.ltx"));
    assert!(LtxIncludeMask::matches(b"a_b_b", b"*_b"));
  }

  #[test]
  fn tells_a_mask_from_a_name() {
    assert!(LtxIncludeMask::is_mask("items\\w_*.ltx"));
    assert!(!LtxIncludeMask::is_mask("items\\w_ak74.ltx"));
  }
}
