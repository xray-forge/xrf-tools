use xrf_renderer_contract::LevelPart;

/// Kind of read that a level's loads run on its source ([`crate::WorldLevelSource`]).
///
/// Names the inputs a load needs ([`crate::WorldLevelSource::launch_inputs`]).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum WorldLevelRead {
  /// Packed sectors ([`crate::WorldLevelSource::pack_sector`]).
  Sectors,
  /// Lights ([`crate::WorldLevelSource::read_lights`]).
  Lights,
  /// Weather data and cycles ([`crate::WorldLevelSource::read_weather`]).
  Weather,
  /// Objects of the spawn ([`crate::WorldLevelSource::read_spawn`]).
  Spawn,
  /// Helpers of the level objects ([`crate::WorldLevelSource::read_helpers`]).
  Helpers,
  /// Visuals of the objects ([`crate::WorldLevelSource::read_spawn_models`]).
  Models,
  /// Grass ([`crate::WorldLevelSource::read_details`]).
  Details,
  /// AI map ([`crate::WorldLevelSource::read_ai_map`]).
  AiMap,
  /// Particle systems ([`crate::WorldLevelSource::read_particles`]).
  Particles,
  /// Zones that slow down far from the camera ([`crate::WorldLevelSource::read_zones`]).
  Zones,
  /// Hemi estimator for objects anywhere ([`crate::WorldLevelSource::read_hemi`]).
  Hemi,
  /// Skeletons and motions of the skinned visuals ([`crate::WorldLevelSource::read_animations`]).
  Animations,
  /// Motions that move objects ([`crate::WorldLevelSource::read_object_motion`]).
  ObjectMotions,
  /// Static sounds and music ([`crate::WorldLevelSource::read_sounds`]).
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

  /// Returns the name used in logs and checks.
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

  /// Lists the reads that a reload of `part` repeats ([`crate::World::reload_scene`]); sectors are restreamed instead.
  pub fn list_reloaded_by(part: LevelPart) -> &'static [Self] {
    match part {
      LevelPart::Sectors => &[],
      // Objects, their models and skeletons, the hemi cubes that light them, and the zones placed by the spawn.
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
