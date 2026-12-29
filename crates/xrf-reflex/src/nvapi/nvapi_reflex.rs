#![expect(unsafe_code, reason = "calls NVAPI's Reflex functions on wgpu's raw D3D12 device")]

use std::ffi::c_void;

use windows::Win32::Graphics::Direct3D12::ID3D12Device;
use windows::core::Interface;

use crate::nvapi::nv_latency_marker_params::NvLatencyMarkerParams;
use crate::nvapi::nv_latency_result_params::NvLatencyResultParams;
use crate::nvapi::nv_set_sleep_mode_params::NvSetSleepModeParams;
use crate::nvapi::nvapi_library::NvapiLibrary;
use crate::reflex_device::ReflexDevice;
use crate::reflex_latency_report::ReflexLatencyReport;
use crate::reflex_marker::ReflexMarker;
use crate::reflex_sleep_mode::ReflexSleepMode;

/// Reflex on a D3D12 device through the driver's NVAPI, which paces the device whatever window it draws.
pub(crate) struct NvapiReflex {
  library: &'static NvapiLibrary,
  raw: ID3D12Device,
  /// Device that owns the raw one above, and the last field, since Direct3D 12 may be unloaded with it.
  _device: wgpu::Device,
}

impl NvapiReflex {
  /// Starts Reflex on `device`, or returns `None` when it is not a D3D12 one.
  pub(crate) fn start(device: &wgpu::Device) -> Option<Result<Self, String>> {
    // SAFETY: the raw device is only read for its interface, kept beside the wgpu device that owns it, and wgpu's own
    // state is untouched.
    let raw: ID3D12Device = unsafe { device.as_hal::<wgpu::hal::api::Dx12>() }.map(|hal| hal.raw_device().clone())?;

    Some(NvapiLibrary::get().map(|library| Self {
      library,
      raw,
      _device: device.clone(),
    }))
  }

  /// Returns the device as the `IUnknown` pointer NVAPI's D3D functions take.
  fn get_device(&self) -> *mut c_void {
    self.raw.as_raw()
  }

  /// Converts NVAPI's `status` for the call `name` into a result.
  fn check(name: &str, status: i32) -> Result<(), String> {
    if status == NvapiLibrary::OK {
      Ok(())
    } else {
      Err(format!("{name} failed with status {status}"))
    }
  }
}

impl ReflexDevice for NvapiReflex {
  fn set_sleep_mode(&mut self, _surface: Option<&wgpu::Surface<'_>>, mode: ReflexSleepMode) -> Result<(), String> {
    let mut params: NvSetSleepModeParams = NvSetSleepModeParams {
      version: NvSetSleepModeParams::VERSION,
      low_latency_mode: u8::from(mode.is_low_latency),
      low_latency_boost: u8::from(mode.is_boost),
      // The driver's frame rate limit stays off, because the application limits frames itself.
      minimum_interval_us: 0,
      use_markers_to_optimize: 0,
      use_min_queue_time: 0,
      reserved: [0; 30],
    };

    // SAFETY: the device is live, and the params are a versioned struct of the layout `nvapi.h` declares.
    Self::check("NvAPI_D3D_SetSleepMode", unsafe {
      (self.library.set_sleep_mode)(self.get_device(), &raw mut params)
    })
  }

  fn sleep(&mut self, _surface: Option<&wgpu::Surface<'_>>) -> Result<(), String> {
    // SAFETY: the device is live.
    Self::check("NvAPI_D3D_Sleep", unsafe { (self.library.sleep)(self.get_device()) })
  }

  fn set_marker(
    &mut self,
    _surface: Option<&wgpu::Surface<'_>>,
    frame: u64,
    marker: ReflexMarker,
  ) -> Result<(), String> {
    let mut params: NvLatencyMarkerParams = NvLatencyMarkerParams {
      version: NvLatencyMarkerParams::VERSION,
      frame_id: frame,
      marker_type: marker as u32,
      reserved0: 0,
      reserved: [0; 56],
    };

    // SAFETY: the device is live, and the params are a versioned struct of the layout `nvapi.h` declares.
    Self::check("NvAPI_D3D_SetLatencyMarker", unsafe {
      (self.library.set_latency_marker)(self.get_device(), &raw mut params)
    })
  }

  fn get_latency(&self, _surface: Option<&wgpu::Surface<'_>>) -> Option<ReflexLatencyReport> {
    // SAFETY: zeroes are a valid value of the plain struct of integers and bytes, its version set next.
    let mut params: Box<NvLatencyResultParams> = Box::new(unsafe { std::mem::zeroed() });

    params.version = NvLatencyResultParams::VERSION;

    // SAFETY: the device is live, and the params are a versioned struct of the layout `nvapi.h` declares, which the
    // driver fills.
    let status: i32 = unsafe { (self.library.get_latency)(self.get_device(), &raw mut *params) };

    (status == NvapiLibrary::OK)
      .then(|| ReflexLatencyReport::of_nvapi(&params))
      .flatten()
  }
}
