/// Identifier of a load, unique in the run.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GameLoadId(u64);

impl GameLoadId {
  /// Creates the id of the run's load number `index`.
  pub(crate) fn new(index: u64) -> Self {
    Self(index)
  }
}
