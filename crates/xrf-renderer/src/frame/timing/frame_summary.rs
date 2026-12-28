use xrf_renderer_contract::{RenderFrameHitch, RenderFramePhases, RenderGroupCost};

/// Costs over a span of frames, in milliseconds.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FrameSummary {
  pub frames_per_second: f32,
  pub frame_time: f32,
  pub frame_time_max: f32,
  pub frame_times: Vec<f32>,
  pub hitches: Vec<RenderFrameHitch>,
  /// Whether the picture was covered throughout.
  pub is_covered: bool,
  pub cpu_time: f32,
  pub cpu_times: Vec<f32>,
  pub gpu_time: Option<f32>,
  pub gpu_times: Vec<f32>,
  pub render_latency: Option<f32>,
  pub phases: RenderFramePhases,
  pub groups: Vec<RenderGroupCost>,
}
