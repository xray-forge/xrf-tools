use crate::nvapi::nv_latency_frame_report::NvLatencyFrameReport;

/// `NV_LATENCY_RESULT_PARAMS_V1`: the driver's report of the last frames it saw markers of (`NvAPI_D3D_GetLatency`),
/// the newest last.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub(crate) struct NvLatencyResultParams {
  /// `NV_LATENCY_RESULT_PARAMS_VER1`.
  pub version: u32,
  pub frame_report: [NvLatencyFrameReport; 64],
  pub reserved: [u8; 32],
}

impl NvLatencyResultParams {
  /// `NV_LATENCY_RESULT_PARAMS_VER1`: the struct's size in the low half, version 1 in the high.
  pub(crate) const VERSION: u32 = size_of::<Self>() as u32 | (1 << 16);
}
