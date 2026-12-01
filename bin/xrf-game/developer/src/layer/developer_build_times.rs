use std::time::Duration;

/// What the layer's last build took on the calling thread, in the two parts the layer itself bounds: egui's run of the
/// frame (the panels, the drawer and the readouts laid out and painted into shapes), then the shapes' tessellation and
/// their painting into the layer the renderer draws, its texture changes with it. Both zero before the first build.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeveloperBuildTimes {
  pub run: Duration,
  pub tessellation: Duration,
}
