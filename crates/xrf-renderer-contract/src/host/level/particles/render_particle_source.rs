use xray_spawn::SpawnId;

/// Source of a placed particle system and the effects or groups it plays, by their names in `particles.xr`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RenderParticleSource {
  /// System placed by the level (`level.ps_static`), playing from load.
  Static { name: String },
  /// `idle_particles` of a zone, playing while the zone is enabled.
  Zone {
    /// Spawn id of the zone, by which its slow mode is switched.
    id: SpawnId,
    idle: String,
  },
  /// Campfire (`CZoneCampfire`): `idle` plays while lit, `enabling` once as it is lit, and `disabled` once as it goes
  /// out.
  Campfire {
    /// Spawn id of the campfire, which its idle light, switching and slow mode use.
    id: SpawnId,
    idle: String,
    disabled: String,
    enabling: String,
  },
  /// `particles` of an artefact (`CArtefact::SwitchAfParticles`), playing while the artefact shows.
  ///
  /// One hidden until a detector finds it shows only when the view shows such objects.
  Artefact { idle: String, is_detector_hidden: bool },
}

impl RenderParticleSource {
  /// Returns the spawn id of the zone or campfire, whose slow mode can stop the idle effect.
  pub fn get_zone(&self) -> Option<SpawnId> {
    match self {
      Self::Zone { id, .. } | Self::Campfire { id, .. } => Some(*id),
      Self::Static { .. } | Self::Artefact { .. } => None,
    }
  }
}
