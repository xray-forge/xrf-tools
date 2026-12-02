use crate::data::lights::light_motion::LightMotion;
use crate::data::lights::zone_sphere::ZoneSphere;

/// Light source, which decides how the light switches, moves and how large it glows.
#[derive(Clone, Debug, PartialEq)]
pub enum LightSource {
  /// A hanging lamp's main or ambient light (`CHangingLamp`).
  Lamp,
  /// Level file light, drawn only with `r2_allow_r1_lights`.
  Level,
  /// An anomalous zone's idle light (`CCustomZone::StartIdleLight`).
  Zone {
    /// Motion moving a torrid zone's light each frame; `None` for a static zone.
    motion: Option<LightMotion>,
    /// Torrid zone sphere in renderer space, relative to the light; the light goes out while the camera is far
    /// (`CTorridZone::light_in_slow_mode`). `None` for an always-on light.
    sphere: Option<ZoneSphere>,
  },
  /// Campfire idle light (`CZoneCampfire`), faded by switching, with the spawned object id.
  Campfire { id: u16 },
  /// An artefact's trail light (`CArtefact::StartLights`).
  Artefact {
    /// Whether the artefact stays hidden until a detector reveals it; its light shows only while a view shows such
    /// artefacts.
    is_detector_hidden: bool,
  },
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

  /// Returns the sphere that switches a torrid zone's light.
  pub fn get_zone_sphere(&self) -> Option<&ZoneSphere> {
    match self {
      Self::Zone { sphere, .. } => sphere.as_ref(),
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
