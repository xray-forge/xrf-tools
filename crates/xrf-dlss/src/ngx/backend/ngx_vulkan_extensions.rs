use std::ffi::CStr;
use std::sync::MutexGuard;
use std::{ptr, slice};

use wgpu::hal::vulkan::CreateInstanceCallbackArgs;
use xrf_error::{XrfError, XrfResult};

use crate::ngx::bindings::*;
use crate::ngx::ngx_application::NgxApplication;
use crate::ngx::ngx_result::NgxResult;
use crate::ngx::sdk::ngx_lock::NgxLock;

/// Vulkan extensions NGX needs of an instance and of a device.
pub(crate) struct NgxVulkanExtensions;

impl NgxVulkanExtensions {
  /// Adds the instance extensions super resolution needs, and ray reconstruction's when the loader has them all.
  ///
  /// Returns whether the loader has super resolution's; when it does not, nothing is added.
  pub(crate) fn add_to_instance(
    application: &NgxApplication,
    args: &mut CreateInstanceCallbackArgs<'_, '_, '_>,
  ) -> XrfResult<bool> {
    // SAFETY: the loader's entry wgpu hands the callback, asked only for the extensions it lists.
    let supported = unsafe { args.entry.enumerate_instance_extension_properties(None) }
      .map_err(|error| XrfError::internal(format!("Vulkan lists no extensions: {error}")))?;
    let has = |names: &[&'static CStr]| {
      names.iter().all(|name| {
        supported
          .iter()
          .any(|extension| extension.extension_name_as_c_str() == Ok(*name))
      })
    };
    let required: Vec<&'static CStr> =
      Self::list_for_instance(application, NVSDK_NGX_Feature_NVSDK_NGX_Feature_SuperSampling)?;

    if !has(&required) {
      log::info!(
        "DLSS is unavailable: Vulkan's loader lacks {}",
        Self::list_missing(&required, |name| has(&[name]))
      );

      return Ok(false);
    }

    let reconstructing: Vec<&'static CStr> =
      Self::list_for_instance(application, NVSDK_NGX_Feature_NVSDK_NGX_Feature_RayReconstruction).unwrap_or_default();

    Self::add_unique(args.extensions, required);

    if has(&reconstructing) {
      Self::add_unique(args.extensions, reconstructing);
    }

    Ok(true)
  }

  /// Returns the device extensions super resolution needs, and ray reconstruction's when the adapter has them all.
  ///
  /// Returns none when the adapter lacks one of super resolution's.
  pub(crate) fn list_supported(
    application: &NgxApplication,
    adapter: &wgpu::hal::vulkan::Adapter,
  ) -> XrfResult<Vec<&'static CStr>> {
    let has = |names: &[&'static CStr]| {
      names
        .iter()
        .all(|name| adapter.physical_device_capabilities().supports_extension(name))
    };
    let mut extensions: Vec<&'static CStr> =
      Self::list_for_device(application, adapter, NVSDK_NGX_Feature_NVSDK_NGX_Feature_SuperSampling)?;

    if !has(&extensions) {
      log::info!(
        "DLSS is unavailable: the Vulkan adapter lacks {}",
        Self::list_missing(&extensions, |name| has(&[name]))
      );

      return Ok(Vec::new());
    }

    let reconstructing: Vec<&'static CStr> = Self::list_for_device(
      application,
      adapter,
      NVSDK_NGX_Feature_NVSDK_NGX_Feature_RayReconstruction,
    )
    .unwrap_or_default();

    if has(&reconstructing) {
      Self::add_unique(&mut extensions, reconstructing);
    }

    Ok(extensions)
  }

  /// Returns whether `device`, opened on `adapter`, has every extension super resolution needs.
  pub(crate) fn has_enabled(
    application: &NgxApplication,
    adapter: &wgpu::hal::vulkan::Adapter,
    device: &wgpu::hal::vulkan::Device,
  ) -> bool {
    Self::list_for_device(application, adapter, NVSDK_NGX_Feature_NVSDK_NGX_Feature_SuperSampling).is_ok_and(|names| {
      names
        .iter()
        .all(|name| device.enabled_device_extensions().contains(name))
    })
  }

  /// Returns the instance extensions NGX needs for `feature`.
  fn list_for_instance(application: &NgxApplication, feature: NVSDK_NGX_Feature) -> XrfResult<Vec<&'static CStr>> {
    // SAFETY: NGX is asked under its lock, the feature info lives for the call, and NGX answers `count` extensions
    // it keeps for the process's life.
    application.with_feature_info(feature, |info| unsafe {
      let _ngx: MutexGuard<'static, ()> = NgxLock::hold();
      let mut extensions: *mut ash::vk::ExtensionProperties = ptr::null_mut();
      let mut count: u32 = 0;

      NgxResult::check(
        NVSDK_NGX_VULKAN_GetFeatureInstanceExtensionRequirements(info, &raw mut count, &raw mut extensions),
        "NGX names no instance extensions",
      )?;

      Ok(Self::list_names(extensions, count))
    })
  }

  /// Returns the device extensions NGX needs for `feature` on the adapter.
  fn list_for_device(
    application: &NgxApplication,
    adapter: &wgpu::hal::vulkan::Adapter,
    feature: NVSDK_NGX_Feature,
  ) -> XrfResult<Vec<&'static CStr>> {
    let instance: ash::vk::Instance = adapter.shared_instance().raw_instance().handle();
    let physical_device: ash::vk::PhysicalDevice = adapter.raw_physical_device();

    // SAFETY: as for the instance's, with the live instance and physical device the adapter was enumerated from.
    application.with_feature_info(feature, |info| unsafe {
      let _ngx: MutexGuard<'static, ()> = NgxLock::hold();
      let mut extensions: *mut ash::vk::ExtensionProperties = ptr::null_mut();
      let mut count: u32 = 0;

      NgxResult::check(
        NVSDK_NGX_VULKAN_GetFeatureDeviceExtensionRequirements(
          instance,
          physical_device,
          info,
          &raw mut count,
          &raw mut extensions,
        ),
        "NGX names no device extensions",
      )?;

      Ok(Self::list_names(extensions, count))
    })
  }

  /// Adds the names that are not already in `extensions`.
  fn add_unique(extensions: &mut Vec<&'static CStr>, names: Vec<&'static CStr>) {
    for name in names {
      if !extensions.contains(&name) {
        extensions.push(name);
      }
    }
  }

  /// Returns the names of the extensions NGX lists, which it keeps for the process's life.
  ///
  /// # Safety
  ///
  /// `extensions` is `count` extensions NGX returned.
  unsafe fn list_names(extensions: *mut ash::vk::ExtensionProperties, count: u32) -> Vec<&'static CStr> {
    if count == 0 {
      return Vec::new();
    }

    // SAFETY: the caller's contract: `count` initialised extensions NGX keeps for the process's life.
    unsafe { slice::from_raw_parts(extensions, count as usize) }
      .iter()
      // SAFETY: Vulkan terminates an extension's name within its fixed array.
      .map(|extension| unsafe { CStr::from_ptr(extension.extension_name.as_ptr()) })
      .collect()
  }

  /// Joins the extensions of `names` that `is_there` does not find, for a log line.
  fn list_missing(names: &[&'static CStr], is_there: impl Fn(&'static CStr) -> bool) -> String {
    names
      .iter()
      .filter(|name| !is_there(name))
      .map(|name| name.to_string_lossy())
      .collect::<Vec<_>>()
      .join(", ")
  }
}
