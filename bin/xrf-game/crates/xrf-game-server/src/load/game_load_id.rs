/// One load the server began, told apart from every other of the run, so a release names the load it lets go.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GameLoadId(u64);

impl GameLoadId {
  /// Creates the id of the run's load numbered `index`.
  pub(crate) fn new(index: u64) -> Self {
    Self(index)
  }
}
