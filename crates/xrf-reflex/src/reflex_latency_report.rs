#[cfg(any(windows, test))]
use crate::nvapi::nv_latency_frame_report::NvLatencyFrameReport;
#[cfg(any(windows, test))]
use crate::nvapi::nv_latency_result_params::NvLatencyResultParams;

/// What the driver's latency report says of the recent frames it has whole.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReflexLatencyReport {
  /// Frames the figures are the means of.
  pub frames: u32,
  /// Mean milliseconds from a frame's simulation start to the GPU finishing it: NVIDIA's game-to-render latency.
  pub game_to_render_latency: f32,
}

#[cfg(any(windows, test))]
impl ReflexLatencyReport {
  /// The report of the driver's `result`, its times in microseconds, over the frames it has both ends of; none where
  /// it has no such frame yet.
  pub(crate) fn of(result: &NvLatencyResultParams) -> Option<Self> {
    let latencies: Vec<u64> = result
      .frame_report
      .iter()
      .filter(|frame| frame.frame_id != 0 && frame.sim_start_time != 0)
      .filter_map(|frame: &NvLatencyFrameReport| frame.gpu_render_end_time.checked_sub(frame.sim_start_time))
      .collect();

    if latencies.is_empty() {
      return None;
    }

    let total_us: u64 = latencies.iter().sum();

    Some(Self {
      frames: latencies.len() as u32,
      game_to_render_latency: (total_us as f64 / latencies.len() as f64 / 1000.0) as f32,
    })
  }
}
