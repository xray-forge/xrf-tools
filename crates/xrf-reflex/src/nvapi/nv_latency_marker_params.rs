/// `NV_LATENCY_MARKER_PARAMS_V1`: one point of a frame told to the driver (`NvAPI_D3D_SetLatencyMarker`).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub(crate) struct NvLatencyMarkerParams {
  /// `NV_LATENCY_MARKER_PARAMS_VER1`.
  pub version: u32,
  /// `frameID`, strictly increasing over the run.
  pub frame_id: u64,
  /// `markerType`, an `NV_LATENCY_MARKER_TYPE`.
  pub marker_type: u32,
  pub reserved0: u64,
  pub reserved: [u8; 56],
}

impl NvLatencyMarkerParams {
  /// `NV_LATENCY_MARKER_PARAMS_VER1`: the struct's size in the low half, version 1 in the high.
  pub(crate) const VERSION: u32 = size_of::<Self>() as u32 | (1 << 16);
}
