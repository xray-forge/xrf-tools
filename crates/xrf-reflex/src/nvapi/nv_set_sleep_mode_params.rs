/// `NV_SET_SLEEP_MODE_PARAMS_V1`: how the driver paces the frames of a device (`NvAPI_D3D_SetSleepMode`).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub(crate) struct NvSetSleepModeParams {
  /// `NV_SET_SLEEP_MODE_PARAMS_VER1`.
  pub version: u32,
  /// `bLowLatencyMode`.
  pub low_latency_mode: u8,
  /// `bLowLatencyBoost`: the GPU held at its highest clocks whatever its load.
  pub low_latency_boost: u8,
  /// `minimumIntervalUs`: the least microseconds between frames, none at zero.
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
