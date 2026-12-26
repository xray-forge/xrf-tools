/// Source of the text in the console's line.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum DevtoolsLineOrigin {
  /// Typed text, or a replacement the user went on editing.
  #[default]
  Typed,
  /// Suggestion at this index.
  Suggestion(usize),
  /// Entered line at this index, oldest first.
  History(usize),
}
