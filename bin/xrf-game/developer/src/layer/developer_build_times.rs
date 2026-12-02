use std::time::Duration;

/// Last build's time on the calling thread in two parts: egui's frame run (layout and shapes), then tessellation and
/// painting into the renderer UI overlay with texture changes. Both zero before the first build.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeveloperBuildTimes {
  pub run: Duration,
  pub tessellation: Duration,
}
