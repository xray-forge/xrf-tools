use xrf_game_archive::Archived;

/// The sense a creature met a stimulus by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Archived)]
pub enum Sense {
  /// Struck by the subject (`CHitMemoryManager`).
  #[archived(tag = 0)]
  Hit,
}

impl Sense {
  /// Returns its printed name, which the developer tools show and agents match on.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Hit => "hit",
    }
  }
}
