/// Line of an encoded table longer than the game's XML reader takes, found by
/// [`crate::xml::translation_line_limit::TranslationLineLimit::find_overlong`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TranslationOverlongLine<'a> {
  /// One-based number, counted by line feeds.
  pub number: usize,
  pub bytes: &'a [u8],
}
