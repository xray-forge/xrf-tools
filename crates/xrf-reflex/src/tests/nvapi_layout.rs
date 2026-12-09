use std::mem::offset_of;

use crate::nvapi::nv_latency_frame_report::NvLatencyFrameReport;
use crate::nvapi::nv_latency_marker_params::NvLatencyMarkerParams;
use crate::nvapi::nv_latency_result_params::NvLatencyResultParams;
use crate::nvapi::nv_set_sleep_mode_params::NvSetSleepModeParams;
use crate::nvapi::nvapi_interface_id::NvapiInterfaceId;
use crate::reflex_marker::ReflexMarker;

// Each struct's size and version word as the pinned `nvapi.h` lays it out under its `#pragma pack(push, 8)`: a struct
// the driver reads with another size refuses the call (`NVAPI_INCOMPATIBLE_STRUCT_VERSION`).
#[test]
fn lays_each_struct_out_at_the_size_and_version_nvapi_declares() {
  assert_eq!(size_of::<NvSetSleepModeParams>(), 44);
  assert_eq!(NvSetSleepModeParams::VERSION, 0x0001_002c);
  assert_eq!(offset_of!(NvSetSleepModeParams, minimum_interval_us), 8);
  assert_eq!(offset_of!(NvSetSleepModeParams, reserved), 14);

  assert_eq!(size_of::<NvLatencyMarkerParams>(), 88);
  assert_eq!(NvLatencyMarkerParams::VERSION, 0x0001_0058);
  assert_eq!(offset_of!(NvLatencyMarkerParams, frame_id), 8);
  assert_eq!(offset_of!(NvLatencyMarkerParams, marker_type), 16);
  assert_eq!(offset_of!(NvLatencyMarkerParams, reserved0), 24);

  assert_eq!(size_of::<NvLatencyFrameReport>(), 240);
  assert_eq!(offset_of!(NvLatencyFrameReport, gpu_active_render_time_us), 112);
  assert_eq!(offset_of!(NvLatencyFrameReport, camera_constructed_time), 120);
  assert_eq!(offset_of!(NvLatencyFrameReport, reserved), 136);

  assert_eq!(size_of::<NvLatencyResultParams>(), 15_400);
  assert_eq!(NvLatencyResultParams::VERSION, 0x0001_3c28);
  assert_eq!(offset_of!(NvLatencyResultParams, frame_report), 8);
}

#[test]
fn numbers_the_markers_and_interface_ids_as_nvapi_does() {
  assert_eq!(ReflexMarker::SimulationStart as u32, 0);
  assert_eq!(ReflexMarker::PresentEnd as u32, 5);
  assert_eq!(ReflexMarker::InputSample as u32, 6);
  assert_eq!(NvapiInterfaceId::INITIALIZE, 0x0150_e828);
  assert_eq!(NvapiInterfaceId::UNLOAD, 0xd22b_dd7e);
  assert_eq!(NvapiInterfaceId::D3D_SET_SLEEP_MODE, 0xac1c_a9e0);
  assert_eq!(NvapiInterfaceId::D3D_SLEEP, 0x852c_d1d2);
  assert_eq!(NvapiInterfaceId::D3D_SET_LATENCY_MARKER, 0xd998_4c05);
  assert_eq!(NvapiInterfaceId::D3D_GET_LATENCY, 0x1a58_7f9c);
}
