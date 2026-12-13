use xrf_game_objects::Archived;

/// Step sound an object played last, which its next step on the same material never repeats.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Archived)]
pub struct LastStepSound {
  pub material: u16,
  /// Index into the material's step sounds.
  pub sound: usize,
}
