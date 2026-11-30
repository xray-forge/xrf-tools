/// A part of a step the state times and names, by its place in the state's list of them
/// ([`crate::LoopState::SPANS`]): the loop keeps its last, mean and worst time over a second beside the loop's own, so
/// the state names its systems while the loop knows none of them, and the state never holds a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoopSpan {
  index: usize,
  name: &'static str,
}

impl LoopSpan {
  /// The span at `index` in the state's list, shown as `name`.
  pub const fn new(index: usize, name: &'static str) -> Self {
    Self { index, name }
  }

  /// Its place in the state's list of spans.
  pub fn get_index(&self) -> usize {
    self.index
  }

  /// What the readouts call it.
  pub fn get_name(&self) -> &'static str {
    self.name
  }
}
