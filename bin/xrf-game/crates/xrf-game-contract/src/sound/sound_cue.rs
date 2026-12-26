use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::sound::sound_kind::SoundKind;

/// Sound that the game makes an object play, which nearby creatures hear in the same tick and presentation plays.
///
/// Presentation plays the sounds of the viewed object at the listener, as X-Ray does for the viewed actor, and all
/// others at `position`.
#[derive(Clone, Debug, PartialEq)]
pub struct SoundCue {
  pub kind: SoundKind,
  /// Path of the sound relative to `sounds\`, without extension.
  pub reference: String,
  /// Object that makes the sound.
  pub object: ObjectId,
  /// Position in engine space.
  pub position: Vec3,
  /// Volume relative to the sound's own, X-Ray's play volume.
  pub volume: f32,
}
