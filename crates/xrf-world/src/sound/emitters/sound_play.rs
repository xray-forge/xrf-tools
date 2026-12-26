use std::time::Duration;

use crate::contract::sound::world_sound_kind::WorldSoundKind;
use crate::host::sound::world_sound::WorldSound;

/// Start parameters of one sound.
pub(crate) struct SoundPlay<'a> {
  pub sound: &'a WorldSound,
  pub kind: WorldSoundKind,
  /// Helper id of the level object it plays at, if any.
  pub object: Option<u32>,
  /// Position in engine space, or relative to the listener for a 2D sound.
  pub position: [f32; 3],
  /// Start of the play in the sound's time.
  pub start: Duration,
  /// Offset into the sound at which it starts, at the sound's own speed.
  pub offset: Duration,
  pub is_looped: bool,
  /// Whether the sound plays 2D whatever its file, `sm_2D`.
  pub is_2d: bool,
  pub volume: f32,
  pub frequency: f32,
  /// Range in metres that replaces the file's, `set_range`.
  pub range: Option<[f32; 2]>,
}

impl<'a> SoundPlay<'a> {
  /// Creates a play of a sound once, at its own volume and speed, in 3D unless its file is stereo.
  pub(crate) fn new(sound: &'a WorldSound, kind: WorldSoundKind, position: [f32; 3], start: Duration) -> Self {
    Self {
      sound,
      kind,
      object: None,
      position,
      start,
      offset: Duration::ZERO,
      is_looped: false,
      is_2d: false,
      volume: 1.0,
      frequency: 1.0,
      range: None,
    }
  }
}
