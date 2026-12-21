/// Where the text standing in the console's line comes from.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum DevtoolsLineOrigin {
  /// Typed, or gone on from.
  #[default]
  Typed,
  /// Put there from the suggestion at this index.
  Suggestion(usize),
  /// Put there from the entered line at this index, oldest first.
  History(usize),
}
