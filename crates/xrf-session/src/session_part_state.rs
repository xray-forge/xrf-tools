/// What a store holds of a part.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum SessionPartState {
  /// Never built, or building for the first time, so not every input of it is recorded yet.
  Unbuilt,
  /// Built, its value held.
  Built,
  /// Built once and its value dropped since, its inputs still recorded; also while it is built again.
  Released,
}
