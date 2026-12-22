use std::sync::{Arc, Mutex};

use xrf_error::XrfResult;

use crate::dlss_render_range::DlssRenderRange;
#[cfg(windows)]
use crate::ngx::backend::ngx_d3d12_resource::NgxD3d12Resource;
use crate::ngx::backend::ngx_vulkan_resource::NgxVulkanResource;
use crate::ngx::bindings::*;
use crate::ngx::feature::ngx_commands::NgxCommands;
use crate::ngx::feature::ngx_feature::NgxFeature;
use crate::ngx::sdk::ngx_sdk::NgxSdk;
use crate::upscaler::dlss_inputs::DlssInputs;
use crate::upscaler::dlss_upscaler_settings::DlssUpscalerSettings;

/// NGX's super resolution feature for one output, and the render sizes it upscales from.
pub(crate) struct NgxSuperResolution {
  feature: NgxFeature,
  pub(crate) render_range: DlssRenderRange,
}

impl NgxSuperResolution {
  /// NGX's render preset hints, one a quality, each set to the preset asked before a feature is made.
  const PRESET_HINTS: [&'static [u8]; 6] = [
    NVSDK_NGX_Parameter_DLSS_Hint_Render_Preset_DLAA,
    NVSDK_NGX_Parameter_DLSS_Hint_Render_Preset_Quality,
    NVSDK_NGX_Parameter_DLSS_Hint_Render_Preset_Balanced,
    NVSDK_NGX_Parameter_DLSS_Hint_Render_Preset_Performance,
    NVSDK_NGX_Parameter_DLSS_Hint_Render_Preset_UltraPerformance,
    NVSDK_NGX_Parameter_DLSS_Hint_Render_Preset_UltraQuality,
  ];

  /// Makes the feature of `settings` with `flags`, on a command buffer submitted at once.
  pub(crate) fn new(
    sdk: &Arc<Mutex<NgxSdk>>,
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    DlssUpscalerSettings {
      output,
      quality,
      preset,
      ..
    }: DlssUpscalerSettings,
    flags: NVSDK_NGX_DLSS_Feature_Flags,
  ) -> XrfResult<Self> {
    let value: NVSDK_NGX_PerfQuality_Value = quality.to_value();
    let [optimal, min, max] = NgxFeature::query_render_sizes(
      sdk,
      (output, quality),
      "DLSS has no render size for the output",
      NGX_DLSS_GET_OPTIMAL_SETTINGS,
    )?;
    let mut parameters = NVSDK_NGX_DLSS_Create_Params {
      Feature: NVSDK_NGX_Feature_Create_Params {
        InWidth: optimal.0,
        InHeight: optimal.1,
        InTargetWidth: output.0,
        InTargetHeight: output.1,
        InPerfQualityValue: value,
      },
      InFeatureCreateFlags: flags,
      InEnableOutputSubrects: false,
    };
    let feature: NgxFeature = NgxFeature::create(
      sdk,
      (device, queue),
      "DLSS cannot upscale to the output",
      // SAFETY: `create` lends the SDK's parameters under NGX's lock and a fresh command list; `parameters` outlives
      // the call.
      |commands, ngx, handle| unsafe {
        NgxFeature::set_preset_hints(ngx, &Self::PRESET_HINTS, preset.to_hint());

        match commands {
          NgxCommands::Vulkan(list) => NGX_VULKAN_CREATE_DLSS_EXT(list, 1, 1, handle, ngx, &raw mut parameters),
          #[cfg(windows)]
          NgxCommands::D3d12(list) => NGX_D3D12_CREATE_DLSS_EXT(list, 1, 1, handle, ngx, &raw mut parameters),
        }
      },
    )?;

    Ok(Self {
      feature,
      render_range: DlssRenderRange { min, max },
    })
  }

  /// Records the upscale of `inputs`: their barriers into `encoder`, NGX's work into the command buffer answered,
  /// which must be submitted right after `encoder`'s commands. Nothing is recorded where it fails.
  pub(crate) fn record(
    &self,
    encoder: &mut wgpu::CommandEncoder,
    adapter: &wgpu::Adapter,
    inputs: &DlssInputs<'_>,
  ) -> XrfResult<wgpu::CommandBuffer> {
    let commands: wgpu::CommandBuffer = self
      .feature
      .evaluate("DLSS refused the frame", |commands, sdk, handle| match commands {
        NgxCommands::Vulkan(list) => Self::evaluate_vulkan(list, (handle, sdk, adapter), inputs),
        #[cfg(windows)]
        NgxCommands::D3d12(list) => Self::evaluate_d3d12(list, (handle, sdk), inputs),
      })?;

    NgxFeature::transition_inputs(encoder, inputs.get_read(), inputs.output);

    Ok(commands)
  }

  /// NGX's upscale of `inputs` recorded into a Vulkan command buffer.
  fn evaluate_vulkan(
    list: ash::vk::CommandBuffer,
    (handle, sdk, adapter): (*mut NVSDK_NGX_Handle, &NgxSdk, &wgpu::Adapter),
    inputs: &DlssInputs<'_>,
  ) -> XrfResult<NVSDK_NGX_Result> {
    // NGX reads these through pointers while it records, so they live until it is done.
    // SAFETY: the inputs are Vulkan views of the device NGX runs on, borrowed past the evaluation.
    let (mut color, mut depth, mut motion, mut output) = unsafe {
      (
        NgxVulkanResource::of(inputs.color, adapter)?,
        NgxVulkanResource::of(inputs.depth, adapter)?,
        NgxVulkanResource::of(inputs.motion, adapter)?,
        NgxVulkanResource::of(inputs.output, adapter)?,
      )
    };
    let origin = NVSDK_NGX_Coordinates { X: 0, Y: 0 };
    // SAFETY: the parameters are plain C data, whose null pointers and zeros NGX reads as the inputs left out.
    let mut parameters = NVSDK_NGX_VK_DLSS_Eval_Params {
      Feature: NVSDK_NGX_VK_Feature_Eval_Params {
        pInColor: &raw mut color,
        pInOutput: &raw mut output,
        InSharpness: 0.0,
      },
      pInDepth: &raw mut depth,
      pInMotionVectors: &raw mut motion,
      InJitterOffsetX: inputs.jitter[0],
      InJitterOffsetY: inputs.jitter[1],
      InRenderSubrectDimensions: NVSDK_NGX_Dimensions {
        Width: inputs.render.0,
        Height: inputs.render.1,
      },
      InReset: i32::from(inputs.is_reset),
      InMVScaleX: inputs.motion_scale[0],
      InMVScaleY: inputs.motion_scale[1],
      InColorSubrectBase: origin,
      InDepthSubrectBase: origin,
      InMVSubrectBase: origin,
      InTranslucencySubrectBase: origin,
      InOutputSubrectBase: origin,
      InToneMapperType: NVSDK_NGX_ToneMapperType_NVSDK_NGX_TONEMAPPER_STRING,
      InFrameTimeDeltaInMsec: inputs.frame_time.as_secs_f32() * 1000.0,
      InPreExposure: inputs.pre_exposure,
      // The optional inputs left out: null resources and zero scalars.
      ..unsafe { std::mem::zeroed() }
    };

    // SAFETY: `evaluate` lends the feature's handle, the SDK's parameters under NGX's lock and a fresh command list,
    // and every resource the parameters point at lives until the call returns.
    Ok(unsafe { NGX_VULKAN_EVALUATE_DLSS_EXT(list, handle, sdk.parameters, &raw mut parameters) })
  }

  /// NGX's upscale of `inputs` recorded into a D3D12 command list.
  #[cfg(windows)]
  fn evaluate_d3d12(
    list: *mut ID3D12GraphicsCommandList,
    (handle, sdk): (*mut NVSDK_NGX_Handle, &NgxSdk),
    inputs: &DlssInputs<'_>,
  ) -> XrfResult<NVSDK_NGX_Result> {
    let origin = NVSDK_NGX_Coordinates { X: 0, Y: 0 };

    // SAFETY: as on Vulkan: zeroed is "left out" for the C struct, the inputs are D3D12 textures alive past the call,
    // and `evaluate` lends the handle, the parameters under NGX's lock and a fresh command list.
    unsafe {
      let mut parameters = NVSDK_NGX_D3D12_DLSS_Eval_Params {
        Feature: NVSDK_NGX_D3D12_Feature_Eval_Params {
          pInColor: NgxD3d12Resource::of(inputs.color)?,
          pInOutput: NgxD3d12Resource::of(inputs.output)?,
          InSharpness: 0.0,
        },
        pInDepth: NgxD3d12Resource::of(inputs.depth)?,
        pInMotionVectors: NgxD3d12Resource::of(inputs.motion)?,
        InJitterOffsetX: inputs.jitter[0],
        InJitterOffsetY: inputs.jitter[1],
        InRenderSubrectDimensions: NVSDK_NGX_Dimensions {
          Width: inputs.render.0,
          Height: inputs.render.1,
        },
        InReset: i32::from(inputs.is_reset),
        InMVScaleX: inputs.motion_scale[0],
        InMVScaleY: inputs.motion_scale[1],
        InColorSubrectBase: origin,
        InDepthSubrectBase: origin,
        InMVSubrectBase: origin,
        InTranslucencySubrectBase: origin,
        InOutputSubrectBase: origin,
        InToneMapperType: NVSDK_NGX_ToneMapperType_NVSDK_NGX_TONEMAPPER_STRING,
        InFrameTimeDeltaInMsec: inputs.frame_time.as_secs_f32() * 1000.0,
        InPreExposure: inputs.pre_exposure,
        // The optional inputs left out: null resources and zero scalars.
        ..std::mem::zeroed()
      };

      Ok(NGX_D3D12_EVALUATE_DLSS_EXT(
        list,
        handle,
        sdk.parameters,
        &raw mut parameters,
      ))
    }
  }
}
