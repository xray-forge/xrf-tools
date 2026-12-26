use std::time::Duration;

/// Progress of a scene's geometry in the simulation.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(
  not(feature = "steam-audio"),
  expect(
    dead_code,
    reason = "only the Steam Audio simulation builds, readies or fails geometry"
  )
)]
pub(crate) enum SceneGeometryState {
  /// None given by the host, so nothing occludes and there is no reverb.
  Absent,
  /// Being read and built on the simulation's thread.
  Building,
  Ready {
    triangles: u32,
    build_time: Duration,
  },
  Failed(String),
}
