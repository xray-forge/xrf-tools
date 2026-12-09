/// A line of an encoded table longer than the game's XML reader takes
/// ([`crate::xml::translation_line_limit::TranslationLineLimit::find_overlong`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TranslationOverlongLine<'a> {
  /// One-based, counted by line feeds as an editor shows them.
  pub number: usize,
  pub bytes: &'a [u8],
}
