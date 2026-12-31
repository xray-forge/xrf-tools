use crate::contract::sound::world_sound_kind::WorldSoundKind;
use crate::host::sound::world_sound_settings::WorldSoundSettings;

/// One-off sound a host plays in a level, such as a footstep.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldOneShotSound {
  /// Path under `sounds` without the extension, or the full path of a file.
  pub reference: String,
  pub kind: WorldSoundKind,
  /// Position in engine space. For a 2D sound it is relative to the listener (`x` right, `z` ahead) and pans a mono
  /// sound; zero plays it centred.
  pub position: [f32; 3],
  /// Whether it plays from the listener, as X-Ray plays first-person actor steps (`sm_2D`).
  pub is_2d: bool,
  pub volume: f32,
  /// Speed of the play, which moves the pitch with it; one is the recording's own.
  pub frequency: f32,
  /// Settings that replace those of the recording, `None` to play by its own.
  pub settings: Option<WorldSoundSettings>,
}
