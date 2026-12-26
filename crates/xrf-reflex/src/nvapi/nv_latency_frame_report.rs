/// `NV_LATENCY_RESULT_PARAMS_V1::FrameReport`: times at which one frame passed each point, in microseconds of the
/// driver's clock.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub(crate) struct NvLatencyFrameReport {
  pub frame_id: u64,
  pub input_sample_time: u64,
  pub sim_start_time: u64,
  pub sim_end_time: u64,
  pub render_submit_start_time: u64,
  pub render_submit_end_time: u64,
  pub present_start_time: u64,
  pub present_end_time: u64,
  pub driver_start_time: u64,
  pub driver_end_time: u64,
  pub os_render_queue_start_time: u64,
  pub os_render_queue_end_time: u64,
  pub gpu_render_start_time: u64,
  pub gpu_render_end_time: u64,
  pub gpu_active_render_time_us: u32,
  pub gpu_frame_time_us: u32,
  pub camera_constructed_time: u64,
  pub cross_adapter_copy_time_us: u32,
  pub ai_frame_time_us: u32,
  pub reserved: [u8; 104],
}
