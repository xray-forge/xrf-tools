use std::time::{Duration, Instant};

use xrf_renderer_contract::CameraFrame;

use crate::level::streaming::spawn_filter::SpawnFilter;

/// Inputs of a level's streaming for a frame.
#[derive(Clone, Copy)]
pub(crate) struct StreamingContext<'a> {
  /// Time of the frame, at which the host's objects are read.
  pub now: Instant,
  /// Time since the last frame on the engine's clock.
  pub step: Duration,
  /// Objects not to show.
  pub hidden: SpawnFilter<'a>,
  /// Camera of the driving viewport; `None` while no viewport shows the scene.
  pub camera: Option<CameraFrame>,
}
