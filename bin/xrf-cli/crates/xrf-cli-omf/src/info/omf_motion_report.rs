use serde::Serialize;
use xray_omf::OmfFile;

/// One motion, joining its parameters with its motion data.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OmfMotionReport {
  accrue: f32,
  falloff: f32,
  flags: u32,
  keyframes: u32,
  label_diverges: bool,
  name: String,
  power: f32,
  speed: f32,
}

impl OmfMotionReport {
  /// Lists every motion of the container, in its order.
  pub(crate) fn list(file: &OmfFile) -> Vec<Self> {
    file
      .bank
      .motions
      .iter()
      .map(|motion| Self {
        accrue: motion.definition.accrue,
        falloff: motion.definition.falloff,
        flags: motion.definition.flags,
        keyframes: motion.payload.count,
        label_diverges: motion.has_diverging_label(),
        name: motion.definition.name.clone(),
        power: motion.definition.power,
        speed: motion.definition.speed,
      })
      .collect()
  }
}
