use crate::host::sound::world_sound::WorldSound;

/// Music track of a level, `SMusicTrack`.
///
/// It is an entry of the section that `game.ltx` names in the level's `music_tracks`:
/// `name = from_hour, to_hour, volume, pause_from_s, pause_to_s`.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldMusicTrack {
  /// Entry name, also the reference of the stereo file.
  pub name: String,
  pub stereo: WorldSound,
  /// Halves `<name>_l` and `<name>_r`, read by the vanilla engine when the stereo file is missing; `None` on the
  /// extended engine.
  pub halves: Option<[WorldSound; 2]>,
  /// Game time of day in which the track may be picked, in milliseconds (`m_ActiveTime`); it may cross midnight.
  pub hours: [u32; 2],
  pub volume: f32,
  /// Range of the random wait after the track ends, in milliseconds (`m_PauseTime`), widened by one when both ends are
  /// equal.
  pub pause: [u32; 2],
}
