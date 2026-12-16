use xrf_game_archive::Archived;

/// The sense a creature met a stimulus by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Archived)]
pub enum Sense {
  /// Struck by the subject (`CHitMemoryManager`).
  #[archived(tag = 0)]
  Hit,
}
