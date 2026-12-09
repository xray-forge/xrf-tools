use crate::dlss_quality::DlssQuality;
use crate::reconstruction::dlss_ray_preset::DlssRayPreset;

/// What a ray reconstructor is made for; any other needs another one.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DlssRaySettings {
  /// The pixels it reconstructs into.
  pub output: (u32, u32),
  pub quality: DlssQuality,
  pub preset: DlssRayPreset,
}
