use xrf_error::XrfResult;
use xrf_renderer_core::RenderPipelineDescription;

use crate::feature::tracing::ray_guides::ray_guides_pass::RayGuidesPass;
use crate::feature::weather::water::draw::water_layouts::WaterLayouts;
use crate::feature::weather::water::reflection::water_reflection::WaterReflection;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::build::pipeline_source::PipelineSource;

/// What every water batch draws with: the nearest water's depth, alone or marking whether any of the refractive water
/// shows, the refractive water's reflection and its resolve over the history, then the surface as the engine draws it
/// or refractive, the refractive one also writing ray reconstruction's guides where it reads them, on a device whose
/// targets hold them all (`GUIDED_BYTES`).
pub(crate) struct WaterPipelines {
  pub depth: wgpu::RenderPipeline,
  pub depth_drawn: wgpu::RenderPipeline,
  pub reflection: wgpu::RenderPipeline,
  pub reflection_resolve: wgpu::RenderPipeline,
  pub engine: wgpu::RenderPipeline,
  pub refractive: wgpu::RenderPipeline,
  pub refractive_guided: Option<wgpu::RenderPipeline>,
}

impl WaterPipelines {
  /// The guides the refractive water writes past the surface's own targets, over the guides pass's: its specular
  /// albedo, its normal with its roughness, and its reflected ray's length.
  pub(crate) const GUIDES: [wgpu::TextureFormat; 3] = [
    RayGuidesPass::SPECULAR_ALBEDO,
    RayGuidesPass::NORMALS,
    RayGuidesPass::HIT_DISTANCE,
  ];
  /// Bytes a sample of the guided surface's targets takes by WebGPU's count, past its default 32: D3D12's and Vulkan's
  /// devices allow 64 and more.
  pub(crate) const GUIDED_BYTES: u32 = 38;

  /// The depth, alone or marking whether the water shows, and the engine's surface from `static/water`, the refractive
  /// surface from `static/water_refractive`, its reflection and resolve from `static/water_reflection`.
  ///
  /// # Errors
  ///
  /// Returns an error when a shader does not compose or compile.
  pub(crate) fn new(source: PipelineSource<'_>, layouts: &WaterLayouts) -> XrfResult<Self> {
    let refractive: [Option<&wgpu::BindGroupLayout>; 4] = layouts.list_with(&layouts.refractive);
    let depth_written: wgpu::DepthStencilState = wgpu::DepthStencilState {
      depth_write_enabled: Some(true),
      ..Self::test_depth()
    };
    let targets: Vec<Option<wgpu::ColorTargetState>> = Self::list_targets();

    Ok(Self {
      depth: source.get_render_pipeline(
        &Self::describe("water depth", "static/water", &layouts.list_with(&layouts.depth))
          .with_depth_stencil(depth_written.clone()),
      )?,
      depth_drawn: source.get_render_pipeline(
        &Self::describe(
          "water depth drawn",
          "static/water",
          &layouts.list_with(&layouts.depth_drawn),
        )
        .with_depth_stencil(depth_written)
        .with_fragment("fs_water_depth_drawn"),
      )?,
      reflection: source.get_render_pipeline(
        &Self::describe(
          "water reflection",
          "static/water_reflection",
          &layouts.list_reflection(),
        )
        .with_fragment("fs_water_reflection")
        .with_targets(vec![Some(WaterReflection::CURRENT_FORMAT.into())]),
      )?,
      reflection_resolve: source.get_render_pipeline(
        &Self::describe(
          "water reflection resolve",
          "static/water_reflection",
          &layouts.list_reflection_resolve(),
        )
        .with_fragment("fs_water_resolve")
        .with_targets(vec![Some(WaterReflection::FORMAT.into())]),
      )?,
      engine: source.get_render_pipeline(
        &Self::describe("water", "static/water", &layouts.list_with(&layouts.engine))
          .with_fragment("fs_water")
          .with_targets(targets.clone()),
      )?,
      refractive: source.get_render_pipeline(
        &Self::describe("water refractive", "static/water_refractive", &refractive)
          .with_fragment("fs_water_refractive")
          .with_targets(targets.clone()),
      )?,
      refractive_guided: (source.device.limits().max_color_attachment_bytes_per_sample >= Self::GUIDED_BYTES)
        .then(|| {
          // The guides are replaced where the refractive water draws.
          let guides = Self::GUIDES.map(|format| Some(format.into()));

          source.get_render_pipeline(
            &Self::describe("water refractive guided", "static/water_refractive", &refractive)
              .with_fragment("fs_water_refractive_guided")
              .with_targets(targets.into_iter().chain(guides).collect()),
          )
        })
        .transpose()?,
    })
  }

  /// A pipeline drawing the water's batches by `module`, tested against the depth and writing none.
  fn describe(
    label: &'static str,
    module: &'static str,
    bind_group_layouts: &[Option<&wgpu::BindGroupLayout>],
  ) -> RenderPipelineDescription {
    RenderPipelineDescription::new(label, module, "vs_water")
      .with_bind_group_layouts(bind_group_layouts)
      .with_primitive(wgpu::PrimitiveState {
        front_face: wgpu::FrontFace::Ccw,
        cull_mode: Some(wgpu::Face::Back),
        ..Default::default()
      })
      .with_depth_stencil(Self::test_depth())
  }

  fn test_depth() -> wgpu::DepthStencilState {
    wgpu::DepthStencilState {
      format: ViewTargets::DEPTH,
      depth_write_enabled: Some(false),
      depth_compare: Some(wgpu::CompareFunction::Greater),
      stencil: Default::default(),
      bias: Default::default(),
    }
  }

  /// What a surface draws into: blended over the scene and the distortion, and its motion replacing what lies under it,
  /// which the resolve would carry the water's pixels by otherwise.
  fn list_targets() -> Vec<Option<wgpu::ColorTargetState>> {
    let blended = |format: wgpu::TextureFormat| {
      Some(wgpu::ColorTargetState {
        format,
        blend: Some(wgpu::BlendState::ALPHA_BLENDING),
        write_mask: wgpu::ColorWrites::ALL,
      })
    };

    vec![
      blended(ViewTargets::SCENE),
      blended(ViewTargets::DISTORTION),
      Some(ViewTargets::MOTION.into()),
    ]
  }
}
