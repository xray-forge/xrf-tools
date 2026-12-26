use std::time::Duration;

/// Time the last build took on the calling thread; both parts are zero before the first build.
///
/// The first part runs egui (layout and shapes); the second tessellates and converts meshes and textures for the
/// renderer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OverlayBuildTimes {
  pub run: Duration,
  pub tessellation: Duration,
}
