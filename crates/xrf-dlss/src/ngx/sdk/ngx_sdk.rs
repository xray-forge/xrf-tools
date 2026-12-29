use std::ptr;
use std::sync::{MutexGuard, Once};
use std::time::Instant;

#[cfg(windows)]
use wgpu::hal::api::Dx12;
use wgpu::hal::api::Vulkan;
#[cfg(windows)]
use windows_core::Interface;
use xrf_error::{XrfError, XrfResult};

use crate::ngx::backend::ngx_api::NgxApi;
use crate::ngx::bindings::*;
use crate::ngx::feature::ngx_retired_feature::NgxRetiredFeature;
use crate::ngx::ngx_application::NgxApplication;
use crate::ngx::ngx_result::NgxResult;
use crate::ngx::sdk::ngx_lock::NgxLock;

/// NGX started on a device, with the parameters its features are made with and the dropped features still to release.
pub(crate) struct NgxSdk {
  pub(crate) parameters: *mut NVSDK_NGX_Parameter,
  pub(crate) device: wgpu::Device,
  pub(crate) api: NgxApi,
  pub(crate) has_ray_reconstruction: bool,
  retired: Vec<NgxRetiredFeature>,
}

// SAFETY: the SDK is reached only through the mutex `Dlss` keeps it in, which only `Send` needs, and NGX's parameters
// only under that mutex and NGX's lock.
unsafe impl Send for NgxSdk {}

impl NgxSdk {
  /// Starts NGX on `device`, a D3D12 device or a Vulkan one opened with NGX's extensions, and asks the driver to update
  /// the runtime libraries.
  ///
  /// # Errors
  ///
  /// Returns an error when NGX does not start or offers no super resolution on the device.
  pub(crate) fn start(application: &NgxApplication, device: &wgpu::Device) -> XrfResult<Self> {
    let api: NgxApi = NgxApi::of(device).ok_or_else(|| XrfError::unsupported("DLSS needs a Vulkan or D3D12 device"))?;

    Self::update(application);

    let ngx: MutexGuard<'static, ()> = NgxLock::hold();

    match api {
      NgxApi::Vulkan => Self::init_vulkan(application, device)?,
      #[cfg(windows)]
      NgxApi::D3d12 => Self::init_d3d12(application, device)?,
    }

    // Owned from here, so an error below shuts NGX down on drop. The drop takes NGX's lock again, so the lock is
    // released first.
    let mut sdk: Self = Self {
      parameters: ptr::null_mut(),
      device: device.clone(),
      api,
      has_ray_reconstruction: false,
      retired: Vec::new(),
    };
    let read: XrfResult<()> = sdk.read_capabilities();

    drop(ngx);
    read?;

    if !sdk.has_ray_reconstruction {
      log::info!("DLSS ray reconstruction is unavailable on this GPU or driver");
    }

    Ok(sdk)
  }

  /// Reads NGX's parameters and whether the device supports super resolution and ray reconstruction; the caller holds
  /// NGX's lock.
  fn read_capabilities(&mut self) -> XrfResult<()> {
    let mut is_available: i32 = 0;

    NgxResult::check(
      // SAFETY: NGX was started on the device under the lock the caller holds, and writes the parameters' pointer into
      // the field it is handed.
      unsafe {
        match self.api {
          NgxApi::Vulkan => NVSDK_NGX_VULKAN_GetCapabilityParameters(&raw mut self.parameters),
          #[cfg(windows)]
          NgxApi::D3d12 => NVSDK_NGX_D3D12_GetCapabilityParameters(&raw mut self.parameters),
        }
      },
      "NGX has no parameters",
    )?;

    NgxResult::check(
      // SAFETY: the parameters are the ones NGX just answered, the name is a terminated SDK constant, and the value is
      // written into a live `i32`.
      unsafe {
        NVSDK_NGX_Parameter_GetI(
          self.parameters,
          NVSDK_NGX_Parameter_SuperSampling_Available.as_ptr().cast(),
          &raw mut is_available,
        )
      },
      "NGX does not say whether it offers super resolution",
    )?;

    if is_available == 0 {
      return Err(XrfError::unsupported(
        "NGX offers no super resolution on this GPU or driver",
      ));
    }

    let mut is_reconstructing: i32 = 0;
    // SAFETY: as above, for the ray reconstruction capability.
    let asked: NVSDK_NGX_Result = unsafe {
      NVSDK_NGX_Parameter_GetI(
        self.parameters,
        NVSDK_NGX_Parameter_SuperSamplingDenoising_Available.as_ptr().cast(),
        &raw mut is_reconstructing,
      )
    };

    self.has_ray_reconstruction = asked == NVSDK_NGX_Result_NVSDK_NGX_Result_Success && is_reconstructing != 0;

    // Every feature is made with these parameters. Without this one, NGX keeps a released feature's memory for the next
    // of its kind: hundreds of megabytes after ray reconstruction.
    // SAFETY: as above; the setter copies the value.
    unsafe {
      NVSDK_NGX_Parameter_SetI(
        self.parameters,
        NVSDK_NGX_Parameter_FreeMemOnReleaseFeature.as_ptr().cast(),
        1,
      );
    }

    Ok(())
  }

  /// Starts NGX on a Vulkan device, with the instance and physical device it was opened on.
  fn init_vulkan(application: &NgxApplication, device: &wgpu::Device) -> XrfResult<()> {
    // SAFETY: the raw handles are only read and handed to NGX, which the caller starts under NGX's lock; the device
    // outlives NGX, which `Drop` shuts down before letting it go. The strings are terminated and outlive the call.
    unsafe {
      let hal = device
        .as_hal::<Vulkan>()
        .ok_or_else(|| XrfError::unsupported("DLSS needs a Vulkan device"))?;
      let shared = hal.shared_instance();
      let instance = shared.raw_instance();
      let engine_version = application.get_engine_version();

      application.with_feature_info(Default::default(), |info| {
        NgxResult::check(
          NVSDK_NGX_VULKAN_Init_with_ProjectID(
            application.get_project().as_ptr(),
            NVSDK_NGX_EngineType_NVSDK_NGX_ENGINE_TYPE_CUSTOM,
            engine_version.as_ptr(),
            info.ApplicationDataPath,
            instance.handle(),
            hal.raw_physical_device(),
            hal.raw_device().handle(),
            shared.entry().static_fn().get_instance_proc_addr,
            instance.fp_v1_0().get_device_proc_addr,
            info.FeatureInfo,
            NVSDK_NGX_Version_NVSDK_NGX_Version_API,
          ),
          "NGX does not start",
        )
      })
    }
  }

  /// Starts NGX on a D3D12 device.
  #[cfg(windows)]
  fn init_d3d12(application: &NgxApplication, device: &wgpu::Device) -> XrfResult<()> {
    // SAFETY: as for Vulkan, with the D3D12 device's raw interface.
    unsafe {
      let hal = device
        .as_hal::<Dx12>()
        .ok_or_else(|| XrfError::unsupported("DLSS needs a D3D12 device"))?;
      let engine_version = application.get_engine_version();

      application.with_feature_info(Default::default(), |info| {
        NgxResult::check(
          NVSDK_NGX_D3D12_Init_with_ProjectID(
            application.get_project().as_ptr(),
            NVSDK_NGX_EngineType_NVSDK_NGX_ENGINE_TYPE_CUSTOM,
            engine_version.as_ptr(),
            info.ApplicationDataPath,
            hal.raw_device().as_raw().cast(),
            info.FeatureInfo,
            NVSDK_NGX_Version_NVSDK_NGX_Version_API,
          ),
          "NGX does not start",
        )
      })
    }
  }

  /// Asks the driver to fetch NVIDIA's newer super resolution and ray reconstruction libraries, once per process on its
  /// own thread.
  fn update(application: &NgxApplication) {
    static UPDATED: Once = Once::new();

    UPDATED.call_once(|| {
      let application: NgxApplication = application.clone();

      std::thread::spawn(move || {
        let _ngx: MutexGuard<'static, ()> = NgxLock::hold();
        let started: Instant = Instant::now();

        for feature in [
          NVSDK_NGX_Feature_NVSDK_NGX_Feature_SuperSampling,
          NVSDK_NGX_Feature_NVSDK_NGX_Feature_RayReconstruction,
        ] {
          // SAFETY: NGX's lock is held, and the feature info lives for the call.
          application.with_feature_info(feature, |info| unsafe {
            NVSDK_NGX_UpdateFeature(&raw const info.Identifier, info.FeatureID);
          });
        }

        log::debug!("DLSS asked for newer libraries in {} ms", started.elapsed().as_millis());
      });
    });
  }

  /// Adds a dropped feature to release later and releases those already finished; the caller holds NGX's lock.
  pub(crate) fn retire(&mut self, feature: NgxRetiredFeature) {
    self.retired.push(feature);
    self.release_finished();
  }

  /// Returns whether the device has finished the work of a retired feature.
  pub(crate) fn has_finished(&self) -> bool {
    self.retired.iter().any(NgxRetiredFeature::is_done)
  }

  /// Releases the retired features whose work the device has finished; the caller holds NGX's lock.
  pub(crate) fn release_finished(&mut self) {
    let api: NgxApi = self.api;

    self.retired.retain(|feature| {
      if !feature.is_done() {
        return true;
      }

      // SAFETY: the caller holds NGX's lock, and the feature's work is done on the device.
      unsafe { Self::release(api, feature.handle) };

      false
    });
  }

  /// Releases a feature made on `api`, logging NGX's error if it refuses.
  ///
  /// # Safety
  ///
  /// NGX's lock is held, and nothing recorded with the feature is still running on the device.
  unsafe fn release(api: NgxApi, handle: *mut NVSDK_NGX_Handle) {
    // SAFETY: the caller's contract: NGX's lock is held and the feature is idle.
    let result: NVSDK_NGX_Result = unsafe {
      match api {
        NgxApi::Vulkan => NVSDK_NGX_VULKAN_ReleaseFeature(handle),
        #[cfg(windows)]
        NgxApi::D3d12 => NVSDK_NGX_D3D12_ReleaseFeature(handle),
      }
    };

    if let Err(error) = NgxResult::check(result, "DLSS does not release a feature") {
      log::error!("{error}");
    }
  }

  /// Releases the parameters, if there are any, and shuts NGX down on the device, logging NGX's errors.
  ///
  /// # Safety
  ///
  /// Nothing NGX recorded is still running on the device.
  unsafe fn shut_down(&mut self) {
    // SAFETY: the caller's contract: the device is idle; the parameters are NGX's own, released once, and the device
    // handle is the one NGX was started on.
    unsafe {
      if !self.parameters.is_null()
        && let Err(error) = NgxResult::check(
          match self.api {
            NgxApi::Vulkan => NVSDK_NGX_VULKAN_DestroyParameters(self.parameters),
            #[cfg(windows)]
            NgxApi::D3d12 => NVSDK_NGX_D3D12_DestroyParameters(self.parameters),
          },
          "NGX's parameters are not released",
        )
      {
        log::error!("{error}");
      }

      let result: Option<NVSDK_NGX_Result> = match self.api {
        NgxApi::Vulkan => self
          .device
          .as_hal::<Vulkan>()
          .map(|hal| NVSDK_NGX_VULKAN_Shutdown1(hal.raw_device().handle())),
        #[cfg(windows)]
        NgxApi::D3d12 => self
          .device
          .as_hal::<Dx12>()
          .map(|hal| NVSDK_NGX_D3D12_Shutdown1(hal.raw_device().as_raw().cast())),
      };

      if let Some(result) = result
        && let Err(error) = NgxResult::check(result, "NGX does not shut down")
      {
        log::error!("{error}");
      }
    }
  }
}

impl Drop for NgxSdk {
  /// Waits for all submitted work through wgpu, then releases the retired features and shuts NGX down.
  fn drop(&mut self) {
    if let Err(error) = self.device.poll(wgpu::PollType::wait_indefinitely()) {
      log::error!("DLSS shuts down on a device that does not finish its work: {error}");
    }

    let _ngx: MutexGuard<'static, ()> = NgxLock::hold();

    for feature in self.retired.drain(..) {
      // SAFETY: NGX's lock is held, and the device finished all its work in the poll above.
      unsafe { Self::release(self.api, feature.handle) };
    }

    // SAFETY: as above.
    unsafe { self.shut_down() };
  }
}
