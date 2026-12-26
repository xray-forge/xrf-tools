use crate::dlss_quality::DlssQuality;
use crate::reconstruction::dlss_ray_preset::DlssRayPreset;

/// Settings a ray reconstructor is created for; changing any needs a new one.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DlssRaySettings {
  /// Output size in pixels.
  pub output: (u32, u32),
  pub quality: DlssQuality,
  pub preset: DlssRayPreset,
}
