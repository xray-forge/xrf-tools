#[cfg(xrf_dlss_sdk)]
use std::sync::{Arc, Mutex};

use xrf_error::XrfResult;

use crate::dlss_quality::DlssQuality;
#[cfg(xrf_dlss_sdk)]
use crate::ngx::{ngx_application::NgxApplication, sdk::ngx_sdk::NgxSdk, sdk::ngx_sdk_guard::NgxSdkGuard};
use crate::reconstruction::dlss_ray_preset::DlssRayPreset;
use crate::reconstruction::dlss_ray_reconstructor::DlssRayReconstructor;
use crate::upscaler::dlss_preset::DlssPreset;
use crate::upscaler::dlss_upscaler::DlssUpscaler;

/// DLSS started on a device: NGX, which each view makes its upscaler or ray reconstructor from.
#[derive(Clone)]
pub struct Dlss {
  #[cfg(xrf_dlss_sdk)]
  sdk: Arc<Mutex<NgxSdk>>,
  #[cfg(xrf_dlss_sdk)]
  adapter: wgpu::Adapter,
  #[cfg(xrf_dlss_sdk)]
  device: wgpu::Device,
  #[cfg(xrf_dlss_sdk)]
  queue: wgpu::Queue,
  #[cfg(not(xrf_dlss_sdk))]
  never: std::convert::Infallible,
}

impl Dlss {
  /// Whether the build has DLSS, built against its SDK.
  pub const IS_BUILT: bool = cfg!(xrf_dlss_sdk);

  /// The file name of the runtime library NGX loads super resolution from, which an application ships, ray
  /// reconstruction's beside it.
  pub const RUNTIME_LIBRARY: &'static str = if cfg!(target_os = "windows") {
    "nvngx_dlss.dll"
  } else {
    "libnvidia-ngx-dlss.so.310.9.16"
  };

  /// NGX on a device: a Vulkan one opened with its instance and device extensions, or a D3D12 one; none where the GPU
  /// or driver has no DLSS.
  #[cfg(xrf_dlss_sdk)]
  pub(crate) fn start(
    application: &NgxApplication,
    adapter: &wgpu::Adapter,
    (device, queue): (&wgpu::Device, &wgpu::Queue),
  ) -> Option<Self> {
    match NgxSdk::start(application, device) {
      Ok(sdk) => Some(Self {
        sdk: Arc::new(Mutex::new(sdk)),
        adapter: adapter.clone(),
        device: device.clone(),
        queue: queue.clone(),
      }),
      Err(error) => {
        log::info!("DLSS is unavailable: {error}");

        None
      }
    }
  }

  /// Releases the features views dropped, once the device has finished their work; NGX's lock is taken only then.
  #[cfg(xrf_dlss_sdk)]
  pub(crate) fn release_dropped(&self) {
    let has_finished: bool = self
      .sdk
      .lock()
      .unwrap_or_else(std::sync::PoisonError::into_inner)
      .has_finished();

    if has_finished {
      NgxSdkGuard::lock(&self.sdk).release_finished();
    }
  }

  /// Whether the GPU and its driver reconstruct rays as well as they upscale.
  pub fn has_ray_reconstruction(&self) -> bool {
    #[cfg(xrf_dlss_sdk)]
    {
      self
        .sdk
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .has_ray_reconstruction
    }

    #[cfg(not(xrf_dlss_sdk))]
    match self.never {}
  }

  /// A ray reconstructor of one view into `output` pixels at a quality and preset, over colour of linear light already
  /// exposed.
  ///
  /// # Errors
  ///
  /// Returns NGX's error where the reconstructor cannot be made.
  pub fn create_ray_reconstructor(
    &self,
    output: (u32, u32),
    (quality, preset): (DlssQuality, DlssRayPreset),
  ) -> XrfResult<DlssRayReconstructor> {
    #[cfg(xrf_dlss_sdk)]
    {
      DlssRayReconstructor::new(
        (&self.sdk, &self.adapter),
        (&self.device, &self.queue),
        (output, quality, preset),
      )
    }

    #[cfg(not(xrf_dlss_sdk))]
    {
      let _ = (output, quality, preset);

      match self.never {}
    }
  }

  /// An upscaler of one view into `output` pixels at a quality and preset, over colour of linear light where
  /// `is_hdr`.
  ///
  /// # Errors
  ///
  /// Returns NGX's error where the upscaler cannot be made.
  pub fn create_upscaler(
    &self,
    output: (u32, u32),
    (quality, preset): (DlssQuality, DlssPreset),
    is_hdr: bool,
  ) -> XrfResult<DlssUpscaler> {
    #[cfg(xrf_dlss_sdk)]
    {
      DlssUpscaler::new(
        (&self.sdk, &self.adapter),
        (&self.device, &self.queue),
        (output, quality, preset, is_hdr),
      )
    }

    #[cfg(not(xrf_dlss_sdk))]
    {
      let _ = (output, quality, preset, is_hdr);

      match self.never {}
    }
  }
}

#[cfg(test)]
mod tests {
  use super::Dlss;

  /// Only the build script enables DLSS, so a supported target missing the SDK would silently build without it.
  #[test]
  fn is_built_where_the_sdk_is_asked_for_and_ships() {
    let is_shipped: bool = cfg!(all(target_arch = "x86_64", any(windows, target_os = "linux")));

    assert_eq!(Dlss::IS_BUILT, cfg!(feature = "sdk") && is_shipped);
  }
}
