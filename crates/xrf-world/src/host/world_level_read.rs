use xrf_renderer_contract::LevelPart;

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

impl WorldLevelRead {
  /// Every read, in declaration order.
  pub const ALL: [Self; 14] = [
    Self::Sectors,
    Self::Lights,
    Self::Weather,
    Self::Spawn,
    Self::Helpers,
    Self::Models,
    Self::Details,
    Self::AiMap,
    Self::Particles,
    Self::Zones,
    Self::Hemi,
    Self::Animations,
    Self::ObjectMotions,
    Self::Sounds,
  ];

  /// Its name, as logs and checks say it.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Sectors => "sectors",
      Self::Lights => "lights",
      Self::Weather => "weather",
      Self::Spawn => "spawn",
      Self::Helpers => "helpers",
      Self::Models => "models",
      Self::Details => "details",
      Self::AiMap => "ai map",
      Self::Particles => "particles",
      Self::Zones => "zones",
      Self::Hemi => "hemi",
      Self::Animations => "animations",
      Self::ObjectMotions => "object motions",
      Self::Sounds => "sounds",
    }
  }

  /// The reads a reload of `part` runs again ([`crate::World::reload_scene`]). Sectors are restreamed instead.
  pub fn list_reloaded_by(part: LevelPart) -> &'static [Self] {
    match part {
      LevelPart::Sectors => &[],
      // The objects, their models and skeletons, the hemi cubes lighting them, and the zones the spawn places.
      LevelPart::Spawn => &[Self::Spawn, Self::Models, Self::Animations, Self::Hemi, Self::Zones],
      LevelPart::Lights => &[Self::Lights],
      LevelPart::Grass => &[Self::Details],
      // The level's sounds name their level objects by helper index.
      LevelPart::Helpers => &[Self::Helpers, Self::Sounds],
      // The camera's hemi estimator traces the collision form the particles collide with.
      LevelPart::Particles => &[Self::Particles, Self::Hemi],
      LevelPart::Weather => &[Self::Weather],
      LevelPart::Motions => &[Self::ObjectMotions],
      LevelPart::AiMap => &[Self::AiMap],
    }
  }
}
