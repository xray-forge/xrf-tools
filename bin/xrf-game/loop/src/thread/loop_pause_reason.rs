use std::fmt;

/// Why the loop is held still: a name the game gives each of its holds, as the developer's pause, so a hold let go by
/// one asker never lets go another's, and whoever reads the loop's pace can say who holds it.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct LoopPauseReason(&'static str);

impl LoopPauseReason {
  /// The hold named `name`, as its asker writes it in a sentence: `developer`, `menu`.
  pub const fn new(name: &'static str) -> Self {
    Self(name)
  }

  /// The hold's name, as a sentence writes it.
  pub fn get_name(&self) -> &'static str {
    self.0
  }
}

impl fmt::Display for LoopPauseReason {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter.write_str(self.0)
  }
}
