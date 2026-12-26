use xrf_error::XrfResult;
use xrf_renderer_core::RenderPipelineDescription;

use crate::feature::effects::rain::draw::rain_layouts::RainLayouts;
use crate::feature::effects::rain::draw::rain_pass::RainPass;
use crate::feature::effects::rain::rings::rain_rings::RainRings;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::build::pipeline_source::PipelineSource;

/// Pipelines of the rain: each drop mode's streaks and splashes, and the refractive drops' rings.
pub(super) struct RainPipelines {
  pub streaks: wgpu::RenderPipeline,
  pub splashes: wgpu::RenderPipeline,
  /// Draws over the shown image, which has no depth of its size.
  pub refractive_streaks: wgpu::RenderPipeline,
  /// Draws in the scene, and bends the ground under the splashes through the distortion target.
  pub refractive_splashes: wgpu::RenderPipeline,
  pub rings: wgpu::RenderPipeline,
}

impl RainPipelines {
  /// Blend over the background by alpha, `blend(true, srcalpha, invsrcalpha)`.
  const OVER: wgpu::BlendComponent = wgpu::BlendComponent {
    src_factor: wgpu::BlendFactor::SrcAlpha,
    dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
    operation: wgpu::BlendOperation::Add,
  };

  pub(super) fn create(source: PipelineSource<'_>, layouts: RainLayouts<'_>) -> XrfResult<Self> {
    let engine: [Option<&wgpu::BindGroupLayout>; 2] = [Some(layouts.view), Some(layouts.rain)];
    let refractive: [Option<&wgpu::BindGroupLayout>; 3] = [Some(layouts.view), Some(layouts.rain), Some(layouts.look)];
    let describe = |vertex: &'static str, fragment: &'static str| {
      RenderPipelineDescription::new("rain", "frame/rain", vertex).with_fragment(fragment)
    };
    // Both sides are drawn, as with the engine's `CULL_NONE`, and tested against the scene's depth.
    let tested: wgpu::DepthStencilState = wgpu::DepthStencilState {
      format: ViewTargets::DEPTH,
      depth_write_enabled: Some(false),
      depth_compare: Some(wgpu::CompareFunction::Greater),
      stencil: Default::default(),
      bias: Default::default(),
    };

    Ok(Self {
      streaks: source.get_render_pipeline(
        &describe("vs_streak", "fs_streak")
          .with_bind_group_layouts(&engine)
          .with_target(Self::get_blended(ViewTargets::SCENE))
          .with_depth_stencil(tested.clone()),
      )?,
      splashes: source.get_render_pipeline(
        &describe("vs_splash", "fs_splash")
          .with_bind_group_layouts(&engine)
          .with_target(Self::get_blended(ViewTargets::SCENE))
          .with_depth_stencil(tested.clone()),
      )?,
      refractive_streaks: source.get_render_pipeline(
        &describe("vs_streak_over", "fs_streak_refractive")
          .with_bind_group_layouts(&refractive)
          .with_target(Self::get_blended(RainPass::LAYER)),
      )?,
      refractive_splashes: source.get_render_pipeline(
        &describe("vs_splash", "fs_splash_refractive")
          .with_bind_group_layouts(&refractive)
          .with_target(Self::get_blended(ViewTargets::SCENE))
          .with_target(Self::get_distorting())
          .with_depth_stencil(tested),
      )?,
      rings: source.get_render_pipeline(
        &describe("vs_ring", "fs_ring")
          .with_bind_group_layouts(&engine)
          .with_target(Self::get_added()),
      )?,
    })
  }

  /// Returns a target of `format` blended by alpha, which keeps its own alpha.
  fn get_blended(format: wgpu::TextureFormat) -> wgpu::ColorTargetState {
    wgpu::ColorTargetState {
      format,
      blend: Some(wgpu::BlendState {
        color: Self::OVER,
        alpha: wgpu::BlendComponent {
          src_factor: wgpu::BlendFactor::One,
          ..Self::OVER
        },
      }),
      write_mask: wgpu::ColorWrites::ALL,
    }
  }

  /// Returns the distortion target blended towards a refractive splash's distortion by its cover, which keeps its own
  /// alpha.
  fn get_distorting() -> wgpu::ColorTargetState {
    wgpu::ColorTargetState {
      format: ViewTargets::DISTORTION,
      blend: Some(wgpu::BlendState {
        color: Self::OVER,
        alpha: wgpu::BlendComponent {
          src_factor: wgpu::BlendFactor::Zero,
          dst_factor: wgpu::BlendFactor::One,
          operation: wgpu::BlendOperation::Add,
        },
      }),
      write_mask: wgpu::ColorWrites::ALL,
    }
  }

  /// Returns the rings' target, which adds all four channels.
  fn get_added() -> wgpu::ColorTargetState {
    let added: wgpu::BlendComponent = wgpu::BlendComponent {
      src_factor: wgpu::BlendFactor::One,
      dst_factor: wgpu::BlendFactor::One,
      operation: wgpu::BlendOperation::Add,
    };

    wgpu::ColorTargetState {
      format: RainRings::FORMAT,
      blend: Some(wgpu::BlendState {
        color: added,
        alpha: added,
      }),
      write_mask: wgpu::ColorWrites::ALL,
    }
  }
}
