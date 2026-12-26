/// `NV_SET_SLEEP_MODE_PARAMS_V1`: the driver's frame pacing for a device, for `NvAPI_D3D_SetSleepMode`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub(crate) struct NvSetSleepModeParams {
  /// `NV_SET_SLEEP_MODE_PARAMS_VER1`.
  pub version: u32,
  /// `bLowLatencyMode`.
  pub low_latency_mode: u8,
  /// `bLowLatencyBoost`: keeps the GPU at its highest clocks under any load.
  pub low_latency_boost: u8,
  /// `minimumIntervalUs`: minimum microseconds between frames, zero for no limit.
  pub minimum_interval_us: u32,
  /// `bUseMarkersToOptimize`.
  pub use_markers_to_optimize: u8,
  /// `bUseMinQueueTime`.
  pub use_min_queue_time: u8,
  pub reserved: [u8; 30],
}

impl NvSetSleepModeParams {
  /// `NV_SET_SLEEP_MODE_PARAMS_VER1`: the struct's size in the low half, version 1 in the high.
  pub(crate) const VERSION: u32 = size_of::<Self>() as u32 | (1 << 16);
}
