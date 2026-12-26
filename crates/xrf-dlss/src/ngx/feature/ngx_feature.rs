use std::ffi::c_uint;
use std::ptr;
use std::sync::{Arc, Mutex};

use ash::vk;
#[cfg(windows)]
use wgpu::hal::api::Dx12;
use wgpu::hal::api::Vulkan;
#[cfg(windows)]
use windows_core::Interface;
use xrf_error::{XrfError, XrfResult};

use crate::dlss_quality::DlssQuality;
use crate::ngx::backend::ngx_api::NgxApi;
use crate::ngx::bindings::*;
use crate::ngx::feature::ngx_commands::NgxCommands;
use crate::ngx::feature::ngx_retired_feature::NgxRetiredFeature;
use crate::ngx::ngx_result::NgxResult;
use crate::ngx::sdk::ngx_sdk::NgxSdk;
use crate::ngx::sdk::ngx_sdk_guard::NgxSdkGuard;

/// NGX feature on a device; dropping it releases it once the device has finished the work submitted with it.
pub(crate) struct NgxFeature {
  handle: *mut NVSDK_NGX_Handle,
  pub(crate) api: NgxApi,
  pub(crate) sdk: Arc<Mutex<NgxSdk>>,
  device: wgpu::Device,
  queue: wgpu::Queue,
}

// SAFETY: the handle is private and reaches NGX only through `evaluate` and `drop`, both holding NGX's lock, and NGX's
// parameters only under the SDK's mutex as well.
unsafe impl Send for NgxFeature {}
// SAFETY: as for `Send`: a shared feature reaches NGX only through those same locked paths.
unsafe impl Sync for NgxFeature {}

impl NgxFeature {
  /// Creates a feature through `create`, which records into a command list submitted at once; `what` starts the error
  /// when NGX refuses.
  pub(crate) fn create(
    sdk: &Arc<Mutex<NgxSdk>>,
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    what: &str,
    create: impl FnOnce(NgxCommands, *mut NVSDK_NGX_Parameter, &mut *mut NVSDK_NGX_Handle) -> NVSDK_NGX_Result,
  ) -> XrfResult<Self> {
    let locked: NgxSdkGuard<'_> = NgxSdkGuard::lock(sdk);
    let api: NgxApi = locked.api;
    let mut handle: *mut NVSDK_NGX_Handle = ptr::null_mut();
    let mut encoder: wgpu::CommandEncoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
      label: Some("dlss create"),
    });
    let parameters: *mut NVSDK_NGX_Parameter = locked.parameters;
    let result: NVSDK_NGX_Result =
      Self::record(api, &mut encoder, |commands| create(commands, parameters, &mut handle))?;

    NgxResult::check(result, what)?;
    queue.submit([encoder.finish()]);
    drop(locked);

    Ok(Self {
      handle,
      api,
      sdk: Arc::clone(sdk),
      device: device.clone(),
      queue: queue.clone(),
    })
  }

  /// Records NGX's evaluation of the feature through `evaluate` and returns its command buffer.
  ///
  /// Submit the buffer right after the commands that prepare its inputs. NGX gets an encoder used for nothing else, so
  /// the state it leaves the command list in affects no later wgpu command.
  pub(crate) fn evaluate(
    &self,
    what: &str,
    evaluate: impl FnOnce(NgxCommands, &NgxSdk, *mut NVSDK_NGX_Handle) -> XrfResult<NVSDK_NGX_Result>,
  ) -> XrfResult<wgpu::CommandBuffer> {
    let mut sdk: NgxSdkGuard<'_> = NgxSdkGuard::lock(&self.sdk);

    sdk.release_finished();

    // Taken before the encoder's hal guard, because holding two at once is a recursive read lock.
    let vulkan: Option<ash::Device> = match self.api {
      // SAFETY: the raw device is only cloned for recording barriers, never destroyed or used past wgpu's device.
      NgxApi::Vulkan => unsafe { self.device.as_hal::<Vulkan>() }.map(|device| device.raw_device().clone()),
      #[cfg(windows)]
      NgxApi::D3d12 => None,
    };
    let mut commands: wgpu::CommandEncoder = self
      .device
      .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("dlss") });
    let result: NVSDK_NGX_Result = Self::record(self.api, &mut commands, |list| {
      // NGX clears and writes its output with transfer and compute commands. wgpu's barriers around it cover only the
      // declared states of its inputs and output, so they do not order those commands.
      if let (Some(device), NgxCommands::Vulkan(buffer)) = (&vulkan, list) {
        // SAFETY: `buffer` is the fresh encoder's, recording on this device outside any pass.
        unsafe { Self::record_vulkan_barrier(device, buffer) };
      }

      let result: XrfResult<NVSDK_NGX_Result> = evaluate(list, &sdk, self.handle);

      if let (Some(device), NgxCommands::Vulkan(buffer)) = (&vulkan, list) {
        // SAFETY: as above, after NGX's commands.
        unsafe { Self::record_vulkan_barrier(device, buffer) };
      }

      result
    })??;

    NgxResult::check(result, what)?;

    Ok(commands.finish())
  }

  /// Returns the optimal, minimum and maximum render sizes for `output` at `quality`, in that order.
  ///
  /// `query` is NGX's helper for the kind of feature. For DLAA all three are the output size.
  pub(crate) fn query_render_sizes(
    sdk: &Mutex<NgxSdk>,
    (output, quality): ((u32, u32), DlssQuality),
    what: &str,
    query: unsafe extern "C" fn(
      *mut NVSDK_NGX_Parameter,
      c_uint,
      c_uint,
      NVSDK_NGX_PerfQuality_Value,
      *mut c_uint,
      *mut c_uint,
      *mut c_uint,
      *mut c_uint,
      *mut c_uint,
      *mut c_uint,
      *mut f32,
    ) -> NVSDK_NGX_Result,
  ) -> XrfResult<[(u32, u32); 3]> {
    let locked: NgxSdkGuard<'_> = NgxSdkGuard::lock(sdk);
    let mut optimal: (u32, u32) = (0, 0);
    let mut max: (u32, u32) = (0, 0);
    let mut min: (u32, u32) = (0, 0);
    let mut sharpness: f32 = 0.0;

    NgxResult::check(
      // SAFETY: the parameters are NGX's, read under the SDK's lock, and every answer is written into a live local.
      unsafe {
        query(
          locked.parameters,
          output.0,
          output.1,
          quality.to_value(),
          &raw mut optimal.0,
          &raw mut optimal.1,
          &raw mut max.0,
          &raw mut max.1,
          &raw mut min.0,
          &raw mut min.1,
          &raw mut sharpness,
        )
      },
      what,
    )?;

    // DLAA queries NGX too, because NGX's helpers record the request on its parameters.
    if quality == DlssQuality::Native {
      return Ok([output; 3]);
    }

    Ok([optimal, min, max])
  }

  /// Sets a feature's render preset hints, one per quality, to `preset` on NGX's parameters.
  ///
  /// Call it under the lock the feature is created under, so another feature cannot change the hints first.
  ///
  /// # Safety
  ///
  /// `parameters` are NGX's, and NGX's lock is held.
  pub(crate) unsafe fn set_preset_hints(parameters: *mut NVSDK_NGX_Parameter, hints: &[&[u8]], preset: u32) {
    for hint in hints {
      // SAFETY: the caller's contract, and each hint is a terminated SDK name.
      unsafe { NVSDK_NGX_Parameter_SetUI(parameters, hint.as_ptr().cast(), preset) };
    }
  }

  /// Records into `encoder` the transitions NGX needs: `inputs` to sampled, `output` to storage.
  pub(crate) fn transition_inputs(
    encoder: &mut wgpu::CommandEncoder,
    inputs: Vec<&wgpu::TextureView>,
    output: &wgpu::TextureView,
  ) {
    encoder.transition_resources(
      std::iter::empty(),
      inputs
        .into_iter()
        .map(|view| wgpu::TextureTransition {
          texture: view.texture(),
          selector: None,
          state: wgpu::TextureUses::RESOURCE,
        })
        .chain([wgpu::TextureTransition {
          texture: output.texture(),
          selector: None,
          state: wgpu::TextureUses::STORAGE_READ_WRITE,
        }]),
    );
  }

  /// Records a barrier between every earlier and later command of `buffer`, without changing layouts.
  ///
  /// # Safety
  ///
  /// `buffer` is recording on `device`, outside a render pass.
  unsafe fn record_vulkan_barrier(device: &ash::Device, buffer: vk::CommandBuffer) {
    let barrier: vk::MemoryBarrier<'_> = vk::MemoryBarrier::default()
      .src_access_mask(vk::AccessFlags::MEMORY_WRITE)
      .dst_access_mask(vk::AccessFlags::MEMORY_READ | vk::AccessFlags::MEMORY_WRITE);

    // SAFETY: the caller's contract; a global memory barrier names no resource that could be gone.
    unsafe {
      device.cmd_pipeline_barrier(
        buffer,
        vk::PipelineStageFlags::ALL_COMMANDS,
        vk::PipelineStageFlags::ALL_COMMANDS,
        vk::DependencyFlags::empty(),
        &[barrier],
        &[],
        &[],
      );
    }
  }

  /// Runs `record` with `encoder`'s raw command list on `api`.
  fn record<T>(api: NgxApi, encoder: &mut wgpu::CommandEncoder, record: impl FnOnce(NgxCommands) -> T) -> XrfResult<T> {
    // SAFETY: the list is the encoder's own, fresh and used for nothing else, and lent to `record` only while wgpu's
    // guard holds it.
    unsafe {
      match api {
        NgxApi::Vulkan => encoder.as_hal_mut::<Vulkan, _, _>(|encoder| {
          let encoder = encoder.ok_or_else(|| XrfError::internal("DLSS records on Vulkan here"))?;

          Ok(record(NgxCommands::Vulkan(encoder.raw_handle())))
        }),
        #[cfg(windows)]
        NgxApi::D3d12 => encoder.as_hal_mut::<Dx12, _, _>(|encoder| {
          let list = encoder
            .and_then(|encoder| encoder.raw_handle())
            .ok_or_else(|| XrfError::internal("DLSS records on D3D12 here"))?;

          Ok(record(NgxCommands::D3d12(list.as_raw().cast())))
        }),
      }
    }
  }
}

impl Drop for NgxFeature {
  /// Hands the feature to the SDK, which releases it once its submitted work is done, without waiting here.
  fn drop(&mut self) {
    NgxSdkGuard::lock(&self.sdk).retire(NgxRetiredFeature::new(self.handle, &self.queue));
  }
}
