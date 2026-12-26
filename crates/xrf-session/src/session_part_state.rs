/// State of a part in a store.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum SessionPartState {
  /// Never built, or building for the first time, so its inputs are not complete.
  Unbuilt,
  /// Built, with its value held.
  Built,
  /// Built once, its value dropped and its inputs kept; also while it is built again.
  Released,
}
