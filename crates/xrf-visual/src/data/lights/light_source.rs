use crate::data::lights::light_motion::LightMotion;

/// Owner of a light, which decides its switching, motion and glow size.
#[derive(Clone, Debug, PartialEq)]
pub enum LightSource {
  /// Main or ambient light of a hanging lamp (`CHangingLamp`).
  Lamp,
  /// Level file light, drawn only with `r2_allow_r1_lights`.
  Level,
  /// Idle light of an anomalous zone (`CCustomZone::StartIdleLight`).
  Zone {
    /// Spawned object id of the zone.
    id: u16,
    /// Motion moving a torrid zone's light each frame; `None` for a static zone.
    motion: Option<LightMotion>,
    /// Whether the light stays lit in the zone's slow mode (`light_in_slow_mode`); a torrid zone's goes out.
    is_lit_in_slow_mode: bool,
  },
  /// Idle light of a campfire (`CZoneCampfire`) with its spawned object id; switching the campfire fades the light.
  Campfire { id: u16 },
  /// Trail light of an artefact (`CArtefact::StartLights`).
  Artefact {
    /// Whether the artefact is hidden until a detector reveals it; the light shows only in a view that shows such
    /// artefacts.
    is_detector_hidden: bool,
  },
  /// Shot flash of a weapon (`CShootingObject::Light_Start`), placed at the barrel.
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

  /// Returns the spawned id of the zone whose slow mode puts the light out.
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
