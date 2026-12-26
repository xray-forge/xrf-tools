use xrf_engine_target::XrayEngine;

use crate::host::sound::level::world_music_track::WorldMusicTrack;
use crate::host::sound::level::world_static_sound::WorldStaticSound;
use crate::host::sound::level::world_zone_sound::WorldZoneSound;

/// Sounds a level plays in any weather (`CLevelSoundManager`): static sounds and music tracks in the game's reading
/// order, and zone sounds in the spawn's order, played by the rules of `engine`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorldLevelSounds {
  pub engine: XrayEngine,
  pub statics: Vec<WorldStaticSound>,
  pub music: Vec<WorldMusicTrack>,
  pub zones: Vec<WorldZoneSound>,
}
