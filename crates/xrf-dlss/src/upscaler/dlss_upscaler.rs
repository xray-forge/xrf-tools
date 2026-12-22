#[cfg(xrf_dlss_sdk)]
use std::sync::{Arc, Mutex};

use xrf_error::XrfResult;

use crate::dlss_render_range::DlssRenderRange;
#[cfg(xrf_dlss_sdk)]
use crate::ngx::{feature::ngx_super_resolution::NgxSuperResolution, sdk::ngx_sdk::NgxSdk};
use crate::upscaler::dlss_inputs::DlssInputs;
use crate::upscaler::dlss_upscaler_settings::DlssUpscalerSettings;

/// One view's DLSS super resolution: what it is made for, and the render sizes it upscales from.
pub struct DlssUpscaler {
  settings: DlssUpscalerSettings,
  #[cfg(xrf_dlss_sdk)]
  feature: NgxSuperResolution,
  #[cfg(xrf_dlss_sdk)]
  adapter: wgpu::Adapter,
  #[cfg(not(xrf_dlss_sdk))]
  never: std::convert::Infallible,
}

impl DlssUpscaler {
  /// Whether it is the upscaler of `settings`, rather than another one being needed.
  pub fn is_fitting(&self, settings: DlssUpscalerSettings) -> bool {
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

  /// Records the upscale of `inputs`: their barriers into `encoder`, and NGX's work into the command buffer answered,
  /// which is submitted right after `encoder`'s commands and before any recorded after them.
  ///
  /// # Errors
  ///
  /// Returns NGX's error where it refuses the inputs, or one where the GPU never made a texture of theirs, as when it was
  /// out of memory; `encoder` stands as it was.
  pub fn record(&self, encoder: &mut wgpu::CommandEncoder, inputs: &DlssInputs<'_>) -> XrfResult<wgpu::CommandBuffer> {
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

  /// NGX's super resolution of `settings`: reversed depth and motion at the render size, exposed by NGX itself over
  /// colour of linear light.
  #[cfg(xrf_dlss_sdk)]
  pub(crate) fn new(
    (sdk, adapter): (&Arc<Mutex<NgxSdk>>, &wgpu::Adapter),
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    settings: DlssUpscalerSettings,
  ) -> XrfResult<Self> {
    use crate::ngx::bindings::*;

    let mut flags: NVSDK_NGX_DLSS_Feature_Flags =
      NVSDK_NGX_DLSS_Feature_Flags_NVSDK_NGX_DLSS_Feature_Flags_DepthInverted
        | NVSDK_NGX_DLSS_Feature_Flags_NVSDK_NGX_DLSS_Feature_Flags_MVLowRes;

    if settings.is_hdr {
      flags |= NVSDK_NGX_DLSS_Feature_Flags_NVSDK_NGX_DLSS_Feature_Flags_IsHDR
        | NVSDK_NGX_DLSS_Feature_Flags_NVSDK_NGX_DLSS_Feature_Flags_AutoExposure;
    }

    let feature: NgxSuperResolution = NgxSuperResolution::new(sdk, (device, queue), settings, flags)?;

    Ok(Self {
      settings,
      feature,
      adapter: adapter.clone(),
    })
  }
}
