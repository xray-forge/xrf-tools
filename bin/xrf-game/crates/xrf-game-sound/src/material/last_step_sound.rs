use xrf_game_serialization::StateSerialize;

/// Last step sound of an object, which its next step on the same material does not repeat.
#[derive(Clone, Copy, Debug, PartialEq, Eq, StateSerialize)]
pub struct LastStepSound {
  pub material: u16,
  /// Index in the material's step sounds.
  pub sound: usize,
}
