use crate::host::sound::world_sound::WorldSound;

/// Static sound of a level, `SStaticSound` (`level.snd_static`), in engine space.
///
/// Each window is `[from, to]` in milliseconds, both zero for none.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldStaticSound {
  pub sound: WorldSound,
  /// Helper id of the level object; `None` when the level's objects could not be listed.
  pub object: Option<u32>,
  pub position: [f32; 3],
  pub volume: f32,
  pub frequency: f32,
  /// Game time of day in which the sound plays, `m_ActiveTime`.
  pub active: [u32; 2],
  /// Range of the random length of a looped play, `m_PlayTime`; zero plays the sound through once.
  pub play: [u32; 2],
  /// Range of the random wait between plays, `m_PauseTime`; zero loops the sound forever.
  pub pause: [u32; 2],
}
