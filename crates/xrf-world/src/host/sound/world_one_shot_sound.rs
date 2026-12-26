use crate::contract::sound::world_sound_kind::WorldSoundKind;

/// One-off sound a host plays in a level, such as a footstep, by reference (relative to `sounds\`, no extension).
#[derive(Clone, Debug, PartialEq)]
pub struct WorldOneShotSound {
  pub reference: String,
  pub kind: WorldSoundKind,
  /// Position in engine space. For a 2D sound it is relative to the listener (`x` right, `z` ahead) and pans a mono
  /// sound; zero plays it centred.
  pub position: [f32; 3],
  /// Whether it plays from the listener, as X-Ray plays first-person actor steps (`sm_2D`).
  pub is_2d: bool,
  pub volume: f32,
}
