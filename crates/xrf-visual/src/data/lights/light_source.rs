use crate::data::lights::light_motion::LightMotion;

/// Light source, which decides how the light switches, moves and how large it glows.
#[derive(Clone, Debug, PartialEq)]
pub enum LightSource {
  /// A hanging lamp's main or ambient light (`CHangingLamp`).
  Lamp,
  /// Level file light, drawn only with `r2_allow_r1_lights`.
  Level,
  /// An anomalous zone's idle light (`CCustomZone::StartIdleLight`).
  Zone {
    /// The zone's spawned object id, which its slow mode is switched by.
    id: u16,
    /// Motion moving a torrid zone's light each frame; `None` for a static zone.
    motion: Option<LightMotion>,
    /// Whether it stays lit while its zone runs slow (`light_in_slow_mode`): a torrid zone's goes out.
    is_lit_in_slow_mode: bool,
  },
  /// Campfire idle light (`CZoneCampfire`), faded by switching, with the spawned object id.
  Campfire { id: u16 },
  /// An artefact's trail light (`CArtefact::StartLights`).
  Artefact {
    /// Whether the artefact stays hidden until a detector reveals it; its light shows only while a view shows such
    /// artefacts.
    is_detector_hidden: bool,
  },
  /// A weapon's shot flash (`CShootingObject::Light_Start`), placed by the world where the shot leaves the barrel.
  Shot,
}

impl LightSource {
  /// Returns the spawned campfire id whose switching fades the light.
  pub fn get_campfire(&self) -> Option<u16> {
    match self {
      Self::Campfire { id } => Some(*id),
      _ => None,
    }
  }

  /// Returns the motion moving a torrid zone's light.
  pub fn get_motion(&self) -> Option<&LightMotion> {
    match self {
      Self::Zone { motion, .. } => motion.as_ref(),
      _ => None,
    }
  }

  /// Returns the spawned id of the zone whose slow mode puts the light out: a torrid zone's.
  pub fn get_slow_mode_zone(&self) -> Option<u16> {
    match self {
      Self::Zone {
        id,
        is_lit_in_slow_mode: false,
        ..
      } => Some(*id),
      _ => None,
    }
  }

  /// Returns whether the light belongs to a detector-hidden artefact.
  pub fn is_detector_hidden(&self) -> bool {
    matches!(
      self,
      Self::Artefact {
        is_detector_hidden: true
      }
    )
  }
}
