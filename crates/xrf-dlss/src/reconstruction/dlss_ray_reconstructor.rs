#[cfg(xrf_dlss_sdk)]
use std::sync::{Arc, Mutex};

use xrf_error::XrfResult;

use crate::dlss_render_range::DlssRenderRange;
#[cfg(xrf_dlss_sdk)]
use crate::ngx::{feature::ngx_ray_reconstruction::NgxRayReconstruction, sdk::ngx_sdk::NgxSdk};
use crate::reconstruction::dlss_ray_inputs::DlssRayInputs;
use crate::reconstruction::dlss_ray_settings::DlssRaySettings;

/// One view's DLSS ray reconstruction: what it is made for, and the render sizes it denoises and upscales from.
pub struct DlssRayReconstructor {
  settings: DlssRaySettings,
  #[cfg(xrf_dlss_sdk)]
  feature: NgxRayReconstruction,
  #[cfg(xrf_dlss_sdk)]
  adapter: wgpu::Adapter,
  #[cfg(not(xrf_dlss_sdk))]
  never: std::convert::Infallible,
}

impl DlssRayReconstructor {
  /// Whether it is the reconstructor of `settings`, rather than another one being needed.
  pub fn is_fitting(&self, settings: DlssRaySettings) -> bool {
    self.settings == settings
  }

  /// The render sizes it upscales from.
  pub fn get_render_range(&self) -> DlssRenderRange {
    #[cfg(xrf_dlss_sdk)]
    {
      self.feature.render_range
    }

    #[cfg(not(xrf_dlss_sdk))]
    match self.never {}
  }

  /// Records the reconstruction of `inputs`: their barriers into `encoder`, and NGX's work into the command buffer
  /// answered, which is submitted right after `encoder`'s commands and before any recorded after them.
  ///
  /// # Errors
  ///
  /// Returns NGX's error where it refuses the inputs, or one where the GPU never made a texture of theirs, as when it was
  /// out of memory; `encoder` stands as it was.
  pub fn record(
    &self,
    encoder: &mut wgpu::CommandEncoder,
    inputs: &DlssRayInputs<'_>,
  ) -> XrfResult<wgpu::CommandBuffer> {
    #[cfg(xrf_dlss_sdk)]
    {
      self.feature.record(encoder, &self.adapter, inputs)
    }

    #[cfg(not(xrf_dlss_sdk))]
    {
      let _ = (encoder, inputs);

      match self.never {}
    }
  }

  /// NGX's ray reconstruction of `settings`: reversed hardware depth and motion at the render size, over colour of
  /// linear light already exposed, as ray reconstruction exposes nothing itself.
  #[cfg(xrf_dlss_sdk)]
  pub(crate) fn new(
    (sdk, adapter): (&Arc<Mutex<NgxSdk>>, &wgpu::Adapter),
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    settings: DlssRaySettings,
  ) -> XrfResult<Self> {
    use crate::ngx::bindings::*;

    let flags: NVSDK_NGX_DLSS_Feature_Flags = NVSDK_NGX_DLSS_Feature_Flags_NVSDK_NGX_DLSS_Feature_Flags_DepthInverted
      | NVSDK_NGX_DLSS_Feature_Flags_NVSDK_NGX_DLSS_Feature_Flags_MVLowRes
      | NVSDK_NGX_DLSS_Feature_Flags_NVSDK_NGX_DLSS_Feature_Flags_IsHDR;
    let feature: NgxRayReconstruction = NgxRayReconstruction::new(sdk, (device, queue), settings, flags)?;

    Ok(Self {
      settings,
      feature,
      adapter: adapter.clone(),
    })
  }
}
