/// One of the reads a level's loads run on its source ([`crate::WorldLevelSource`]), by which the source names the
/// shared reads it takes as inputs ([`crate::WorldLevelSource::launch_inputs`]).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum WorldLevelRead {
  /// The level's sectors, packed ([`crate::WorldLevelSource::pack_sector`]).
  Sectors,
  /// Its lights ([`crate::WorldLevelSource::read_lights`]).
  Lights,
  /// What its weathers play with, and their cycles ([`crate::WorldLevelSource::read_weather`]).
  Weather,
  /// The objects of its spawn ([`crate::WorldLevelSource::read_spawn`]).
  Spawn,
  /// Its level objects' helpers ([`crate::WorldLevelSource::read_helpers`]).
  Helpers,
  /// Visuals its objects stand as ([`crate::WorldLevelSource::read_spawn_models`]).
  Models,
  /// Its grass ([`crate::WorldLevelSource::read_details`]).
  Details,
  /// Its AI map ([`crate::WorldLevelSource::read_ai_map`]).
  AiMap,
  /// Its particle systems ([`crate::WorldLevelSource::read_particles`]).
  Particles,
  /// Its zones that slow far from the camera ([`crate::WorldLevelSource::read_zones`]).
  Zones,
  /// How it lights an object anywhere ([`crate::WorldLevelSource::read_hemi`]).
  Hemi,
  /// What its skinned visuals play motions on ([`crate::WorldLevelSource::read_animations`]).
  Animations,
  /// The motions its objects move along ([`crate::WorldLevelSource::read_object_motion`]).
  ObjectMotions,
  /// Its static sounds and music ([`crate::WorldLevelSource::read_sounds`]).
  Sounds,
}
