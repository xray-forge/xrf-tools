#![cfg_attr(
  windows,
  expect(unsafe_code, reason = "calls NVAPI's Reflex functions on wgpu's raw D3D12 device")
)]

#[cfg(windows)]
use std::ffi::c_void;

#[cfg(windows)]
use windows::Win32::Graphics::Direct3D12::ID3D12Device;
#[cfg(windows)]
use windows::core::Interface;

#[cfg(windows)]
use crate::nvapi::nv_latency_marker_params::NvLatencyMarkerParams;
#[cfg(windows)]
use crate::nvapi::nv_latency_result_params::NvLatencyResultParams;
#[cfg(windows)]
use crate::nvapi::nv_set_sleep_mode_params::NvSetSleepModeParams;
#[cfg(windows)]
use crate::nvapi::nvapi_library::NvapiLibrary;
use crate::reflex_latency_report::ReflexLatencyReport;
use crate::reflex_marker::ReflexMarker;
use crate::reflex_sleep_mode::ReflexSleepMode;

/// NVIDIA Reflex on one D3D12 device through the driver's NVAPI: sleep mode, per-frame sleep, markers and latency
/// report.
///
/// Make every call on the render thread.
pub struct Reflex {
  #[cfg(windows)]
  library: NvapiLibrary,
  #[cfg(windows)]
  device: ID3D12Device,
}

impl Reflex {
  /// Starts Reflex on `device`.
  ///
  /// # Errors
  ///
  /// Returns the reason when the platform is not Windows, the device is not D3D12, there is no NVIDIA driver, or it
  /// lacks Reflex's functions.
  pub fn start(device: &wgpu::Device) -> Result<Self, String> {
    #[cfg(windows)]
    {
      // SAFETY: the raw device is only read for its interface, kept by the reference counting COM gives it, and wgpu's
      // own state is untouched.
      let raw: ID3D12Device = unsafe { device.as_hal::<wgpu::hal::api::Dx12>() }
        .map(|hal| hal.raw_device().clone())
        .ok_or_else(|| String::from("the GPU draws through Vulkan, and Reflex runs on D3D12 alone"))?;

      Ok(Self {
        library: NvapiLibrary::load()?,
        device: raw,
      })
    }

    #[cfg(not(windows))]
    {
      let _ = device;

      Err(String::from("Reflex runs on Windows alone"))
    }
  }

  /// Sets the driver's frame pacing for the device, from the next frame on.
  ///
  /// NVIDIA asks to call it only when the mode changes, not every frame.
  pub fn set_sleep_mode(&self, mode: ReflexSleepMode) -> Result<(), String> {
    #[cfg(windows)]
    {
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

    #[cfg(not(windows))]
    {
      let _ = mode;

      Ok(())
    }
  }

  /// Blocks until the driver wants the frame to start; call it once at the start of each frame, before reading input.
  pub fn sleep(&self) -> Result<(), String> {
    #[cfg(windows)]
    {
      // SAFETY: the device is live.
      Self::check("NvAPI_D3D_Sleep", unsafe { (self.library.sleep)(self.get_device()) })
    }

    #[cfg(not(windows))]
    Ok(())
  }

  /// Reports to the driver that frame `frame` reached `marker`; frame numbers must strictly increase.
  pub fn set_marker(&self, frame: u64, marker: ReflexMarker) -> Result<(), String> {
    #[cfg(windows)]
    {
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

    #[cfg(not(windows))]
    {
      let _ = (frame, marker);

      Ok(())
    }
  }

  /// Returns the driver's latency report of recent frames, or `None` when it has no complete frame or gives no report.
  pub fn get_latency(&self) -> Option<ReflexLatencyReport> {
    #[cfg(windows)]
    {
      // SAFETY: zeroes are a valid value of the plain struct of integers and bytes, its version set next.
      let mut params: Box<NvLatencyResultParams> = Box::new(unsafe { std::mem::zeroed() });

      params.version = NvLatencyResultParams::VERSION;

      // SAFETY: the device is live, and the params are a versioned struct of the layout `nvapi.h` declares, which the
      // driver fills.
      let status: i32 = unsafe { (self.library.get_latency)(self.get_device(), &raw mut *params) };

      (status == NvapiLibrary::OK)
        .then(|| ReflexLatencyReport::of(&params))
        .flatten()
    }

    #[cfg(not(windows))]
    None
  }

  /// Returns the device as the `IUnknown` pointer NVAPI's D3D functions take.
  #[cfg(windows)]
  fn get_device(&self) -> *mut c_void {
    self.device.as_raw()
  }

  /// Converts NVAPI's `status` for the call `name` into a result.
  #[cfg(windows)]
  fn check(name: &str, status: i32) -> Result<(), String> {
    if status == NvapiLibrary::OK {
      Ok(())
    } else {
      Err(format!("{name} failed with status {status}"))
    }
  }
}
