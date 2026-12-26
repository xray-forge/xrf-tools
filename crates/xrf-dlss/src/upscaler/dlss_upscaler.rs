#[cfg(xrf_dlss_sdk)]
use std::sync::{Arc, Mutex};

use xrf_error::XrfResult;

use crate::dlss_render_range::DlssRenderRange;
#[cfg(xrf_dlss_sdk)]
use crate::ngx::{feature::ngx_super_resolution::NgxSuperResolution, sdk::ngx_sdk::NgxSdk};
use crate::upscaler::dlss_inputs::DlssInputs;
use crate::upscaler::dlss_upscaler_settings::DlssUpscalerSettings;

/// DLSS super resolution of one view.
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
  /// Returns whether the upscaler was created for `settings`; otherwise the view needs a new one.
  pub fn is_fitting(&self, settings: DlssUpscalerSettings) -> bool {
    self.settings == settings
  }

  /// Returns the render sizes it accepts.
  pub fn get_render_range(&self) -> DlssRenderRange {
    #[cfg(xrf_dlss_sdk)]
    {
      self.feature.render_range
    }

    #[cfg(not(xrf_dlss_sdk))]
    match self.never {}
  }

  /// Records the barriers of `inputs` into `encoder` and returns NGX's work.
  ///
  /// Submit the returned buffer right after `encoder`'s commands and before anything recorded later.
  ///
  /// # Errors
  ///
  /// Returns an error when NGX refuses the inputs, or when the GPU never created one of their textures, for example
  /// when it was out of memory; nothing is then recorded into `encoder`.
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

  /// Creates NGX's super resolution for `settings`, with reversed depth and motion at the render size.
  ///
  /// NGX applies exposure itself when the colour is linear light.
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
