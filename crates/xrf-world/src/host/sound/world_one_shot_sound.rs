use crate::contract::sound::world_sound_kind::WorldSoundKind;

/// One-off sound a host plays in a level, such as actor footsteps, by reference (relative to `sounds\`, no extension).
/// The level source reads each sound once.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldOneShotSound {
  pub reference: String,
  pub kind: WorldSoundKind,
  /// Position in engine space. For 2D sounds it is relative to the listener (right along `x`, ahead along `z`) and pans
  /// a mono sound; zero plays it centred.
  pub position: [f32; 3],
  /// Whether it plays from the listener, as X-Ray plays first-person actor steps (`sm_2D`).
  pub is_2d: bool,
  pub volume: f32,
}
