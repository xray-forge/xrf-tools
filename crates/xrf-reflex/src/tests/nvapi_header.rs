#![cfg(xrf_reflex_sdk)]
#![expect(unsafe_code, reason = "reads what the compiled probe of NVAPI's headers declares")]

use std::ffi::{CStr, c_char};
use std::mem::offset_of;

use crate::nvapi::nv_latency_frame_report::NvLatencyFrameReport;
use crate::nvapi::nv_latency_marker_params::NvLatencyMarkerParams;
use crate::nvapi::nv_latency_result_params::NvLatencyResultParams;
use crate::nvapi::nv_set_sleep_mode_params::NvSetSleepModeParams;
use crate::nvapi::nvapi_interface_id::NvapiInterfaceId;
use crate::reflex_marker::ReflexMarker;

unsafe extern "C" {
  static xrf_nvapi_set_sleep_mode_size: u32;
  static xrf_nvapi_set_sleep_mode_version: u32;
  static xrf_nvapi_set_sleep_mode_offsets: [u32; 7];
  static xrf_nvapi_latency_marker_size: u32;
  static xrf_nvapi_latency_marker_version: u32;
  static xrf_nvapi_latency_marker_offsets: [u32; 5];
  static xrf_nvapi_latency_marker_types: [u32; 7];
  static xrf_nvapi_latency_result_size: u32;
  static xrf_nvapi_latency_result_version: u32;
  static xrf_nvapi_latency_result_offsets: [u32; 3];
  static xrf_nvapi_frame_report_size: u32;
  static xrf_nvapi_frame_report_offsets: [u32; 7];
  static xrf_nvapi_ok: u32;
  fn xrf_nvapi_interface_id(name: *const c_char) -> u32;
}

fn offset(offset: usize) -> u32 {
  u32::try_from(offset).expect("an offset in a small struct")
}

#[test]
fn matches_the_sleep_mode_params_nvapi_h_declares() {
  // SAFETY: plain reads of constants the probe compiled from the pinned headers.
  let (size, version, offsets) = unsafe {
    (
      xrf_nvapi_set_sleep_mode_size,
      xrf_nvapi_set_sleep_mode_version,
      xrf_nvapi_set_sleep_mode_offsets,
    )
  };

  assert_eq!(size_of::<NvSetSleepModeParams>() as u32, size);
  assert_eq!(NvSetSleepModeParams::VERSION, version);
  assert_eq!(
    [
      offset(offset_of!(NvSetSleepModeParams, version)),
      offset(offset_of!(NvSetSleepModeParams, low_latency_mode)),
      offset(offset_of!(NvSetSleepModeParams, low_latency_boost)),
      offset(offset_of!(NvSetSleepModeParams, minimum_interval_us)),
      offset(offset_of!(NvSetSleepModeParams, use_markers_to_optimize)),
      offset(offset_of!(NvSetSleepModeParams, use_min_queue_time)),
      offset(offset_of!(NvSetSleepModeParams, reserved)),
    ],
    offsets
  );
}

#[test]
fn matches_the_latency_marker_params_and_types_nvapi_h_declares() {
  // SAFETY: plain reads of constants the probe compiled from the pinned headers.
  let (size, version, offsets, types) = unsafe {
    (
      xrf_nvapi_latency_marker_size,
      xrf_nvapi_latency_marker_version,
      xrf_nvapi_latency_marker_offsets,
      xrf_nvapi_latency_marker_types,
    )
  };

  assert_eq!(size_of::<NvLatencyMarkerParams>() as u32, size);
  assert_eq!(NvLatencyMarkerParams::VERSION, version);
  assert_eq!(
    [
      offset(offset_of!(NvLatencyMarkerParams, version)),
      offset(offset_of!(NvLatencyMarkerParams, frame_id)),
      offset(offset_of!(NvLatencyMarkerParams, marker_type)),
      offset(offset_of!(NvLatencyMarkerParams, reserved0)),
      offset(offset_of!(NvLatencyMarkerParams, reserved)),
    ],
    offsets
  );
  assert_eq!(
    [
      ReflexMarker::SimulationStart,
      ReflexMarker::SimulationEnd,
      ReflexMarker::RenderSubmitStart,
      ReflexMarker::RenderSubmitEnd,
      ReflexMarker::PresentStart,
      ReflexMarker::PresentEnd,
      ReflexMarker::InputSample,
    ]
    .map(|marker| marker as u32),
    types
  );
}

#[test]
fn matches_the_latency_result_params_nvapi_h_declares() {
  // SAFETY: plain reads of constants the probe compiled from the pinned headers.
  let (size, version, offsets, report_size, report_offsets, ok) = unsafe {
    (
      xrf_nvapi_latency_result_size,
      xrf_nvapi_latency_result_version,
      xrf_nvapi_latency_result_offsets,
      xrf_nvapi_frame_report_size,
      xrf_nvapi_frame_report_offsets,
      xrf_nvapi_ok,
    )
  };

  assert_eq!(size_of::<NvLatencyResultParams>() as u32, size);
  assert_eq!(NvLatencyResultParams::VERSION, version);
  assert_eq!(
    [
      offset(offset_of!(NvLatencyResultParams, version)),
      offset(offset_of!(NvLatencyResultParams, frame_report)),
      offset(offset_of!(NvLatencyResultParams, reserved)),
    ],
    offsets
  );
  assert_eq!(size_of::<NvLatencyFrameReport>() as u32, report_size);
  assert_eq!(
    [
      offset(offset_of!(NvLatencyFrameReport, frame_id)),
      offset(offset_of!(NvLatencyFrameReport, input_sample_time)),
      offset(offset_of!(NvLatencyFrameReport, sim_start_time)),
      offset(offset_of!(NvLatencyFrameReport, gpu_render_end_time)),
      offset(offset_of!(NvLatencyFrameReport, gpu_active_render_time_us)),
      offset(offset_of!(NvLatencyFrameReport, camera_constructed_time)),
      offset(offset_of!(NvLatencyFrameReport, reserved)),
    ],
    report_offsets
  );
  assert_eq!(ok, 0);
}

#[test]
fn resolves_each_function_by_the_id_nvapi_interface_h_lists() {
  let id = |name: &CStr| {
    // SAFETY: the probe scans the header's interface table for a NUL-terminated name.
    unsafe { xrf_nvapi_interface_id(name.as_ptr()) }
  };

  assert_eq!(NvapiInterfaceId::INITIALIZE, id(c"NvAPI_Initialize"));
  assert_eq!(NvapiInterfaceId::UNLOAD, id(c"NvAPI_Unload"));
  assert_eq!(NvapiInterfaceId::D3D_SET_SLEEP_MODE, id(c"NvAPI_D3D_SetSleepMode"));
  assert_eq!(NvapiInterfaceId::D3D_SLEEP, id(c"NvAPI_D3D_Sleep"));
  assert_eq!(
    NvapiInterfaceId::D3D_SET_LATENCY_MARKER,
    id(c"NvAPI_D3D_SetLatencyMarker")
  );
  assert_eq!(NvapiInterfaceId::D3D_GET_LATENCY, id(c"NvAPI_D3D_GetLatency"));
}
