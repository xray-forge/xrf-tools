use crate::host::world_level_part::WorldLevelPart;

/// Kind of read that a level's loads run on its source ([`crate::WorldSceneSource`]).
///
/// Names the inputs a load needs ([`crate::WorldSceneSource::launch_inputs`]).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum WorldLevelRead {
  /// Packed sectors ([`crate::WorldSceneSource::pack_sector`]).
  Sectors,
  /// Lights ([`crate::WorldSceneSource::read_lights`]).
  Lights,
  /// Weather data and cycles ([`crate::WorldSceneSource::read_weather`]).
  Weather,
  /// Objects of the spawn ([`crate::WorldSceneSource::read_spawn`]).
  Spawn,
  /// Helpers of the level objects ([`crate::WorldSceneSource::read_helpers`]).
  Helpers,
  /// Visuals of the objects ([`crate::WorldSceneSource::read_spawn_models`]).
  Models,
  /// Grass ([`crate::WorldSceneSource::read_grass`]).
  Grass,
  /// AI map ([`crate::WorldSceneSource::read_ai_map`]).
  AiMap,
  /// Particle systems ([`crate::WorldSceneSource::read_particles`]).
  Particles,
  /// Zones that slow down far from the camera ([`crate::WorldSceneSource::read_zones`]).
  Zones,
  /// Hemi estimator for objects anywhere ([`crate::WorldSceneSource::read_hemi`]).
  Hemi,
  /// Skeletons and motions of the skinned visuals ([`crate::WorldSceneSource::read_animations`]).
  Animations,
  /// Motions that move objects ([`crate::WorldSceneSource::read_object_motion`]).
  ObjectMotions,
  /// Static sounds and music ([`crate::WorldSceneSource::read_sounds`]).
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
    Self::Grass,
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
      Self::Grass => "grass",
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
  pub fn list_reloaded_by(part: WorldLevelPart) -> &'static [Self] {
    match part {
      WorldLevelPart::Sectors => &[],
      // Objects, their models and skeletons, the hemi cubes that light them, and the zones placed by the spawn.
      WorldLevelPart::Spawn => &[Self::Spawn, Self::Models, Self::Animations, Self::Hemi, Self::Zones],
      WorldLevelPart::Lights => &[Self::Lights],
      WorldLevelPart::Grass => &[Self::Grass],
      // The level's sounds name their level objects by helper index.
      WorldLevelPart::Helpers => &[Self::Helpers, Self::Sounds],
      // The camera's hemi estimator traces the collision form the particles collide with.
      WorldLevelPart::Particles => &[Self::Particles, Self::Hemi],
      WorldLevelPart::Weather => &[Self::Weather],
      WorldLevelPart::Motions => &[Self::ObjectMotions],
      WorldLevelPart::AiMap => &[Self::AiMap],
    }
  }
}
