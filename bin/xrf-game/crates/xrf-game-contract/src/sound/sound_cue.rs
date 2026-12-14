use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::sound::sound_cue_kind::SoundCueKind;

/// A sound the game decided an object makes, which presentation plays and the loop never hears again: the sound, its
/// object, where and how loud. Presentation plays an object it views from as X-Ray plays the viewed actor's sounds,
/// from the listener; everyone else's at `position`.
#[derive(Clone, Debug, PartialEq)]
pub struct SoundCue {
  pub kind: SoundCueKind,
  /// Sound relative to `sounds\`, no extension.
  pub reference: String,
  /// Object making it.
  pub object: ObjectId,
  /// Where it sounds in engine space, for listeners elsewhere.
  pub position: Vec3,
  /// Volume against the sound's own, X-Ray's play volume.
  pub volume: f32,
}
