#[cfg(any(windows, test))]
use crate::nvapi::nv_latency_frame_report::NvLatencyFrameReport;
#[cfg(any(windows, test))]
use crate::nvapi::nv_latency_result_params::NvLatencyResultParams;

/// Summary of the driver's latency report over its recent complete frames.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReflexLatencyReport {
  /// Frames averaged.
  pub frames: u32,
  /// Mean milliseconds from a frame's simulation start to the GPU finishing it, NVIDIA's game-to-render latency.
  pub game_to_render_latency: f32,
}

#[cfg(any(windows, test))]
impl ReflexLatencyReport {
  /// Averages the frames of NVAPI's `result`.
  pub(crate) fn of_nvapi(result: &NvLatencyResultParams) -> Option<Self> {
    Self::of_spans(
      result
        .frame_report
        .iter()
        .filter(|frame| frame.frame_id != 0)
        .map(|frame: &NvLatencyFrameReport| (frame.sim_start_time, frame.gpu_render_end_time)),
    )
  }
}

#[cfg(any(test, not(target_vendor = "apple")))]
impl ReflexLatencyReport {
  /// Averages the `spans` from a frame's simulation start to its GPU end, in microseconds, that have both; returns
  /// `None` when there are none.
  pub(crate) fn of_spans(spans: impl Iterator<Item = (u64, u64)>) -> Option<Self> {
    let latencies: Vec<u64> = spans
      .filter(|&(start, _)| start != 0)
      .filter_map(|(start, end)| end.checked_sub(start))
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
