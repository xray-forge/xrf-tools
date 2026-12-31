/// Playback settings of a sound, given by the host in place of the settings its recording has.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldSoundSettings {
  /// Distances in metres up to which the sound plays at full volume and beyond which it is silent.
  pub min_distance: f32,
  pub max_distance: f32,
  pub base_volume: f32,
  /// Whether walls muffle the sound.
  pub is_occluded: bool,
}
