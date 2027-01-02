use xrf_error::XrfResult;
use xrf_renderer_core::RenderPipelineDescription;
use xrf_renderer_scene::ViewTargets;

use crate::feature::tracing::ray_guides::ray_guides_pass::RayGuidesPass;
use crate::feature::weather::water::draw::water_layouts::WaterLayouts;
use crate::feature::weather::water::reflection::water_reflection::WaterReflection;
use crate::pass::build::pipeline_source::PipelineSource;

/// Pipelines of the water batches.
///
/// The nearest depth, alone or also marking visible refractive water, the refractive water's reflection and its
/// resolve, and the surface reflecting the sky, in a flat colour or refractive. The guided refractive surface also
/// writes ray reconstruction's guides, on a device whose targets hold them all (`GUIDED_BYTES`).
pub(crate) struct WaterPipelines {
  pub depth: wgpu::RenderPipeline,
  pub depth_drawn: wgpu::RenderPipeline,
  pub reflection: wgpu::RenderPipeline,
  pub reflection_resolve: wgpu::RenderPipeline,
  pub sky_reflection: wgpu::RenderPipeline,
  pub flat_color: wgpu::RenderPipeline,
  pub refractive: wgpu::RenderPipeline,
  pub refractive_guided: Option<wgpu::RenderPipeline>,
}

impl WaterPipelines {
  /// Guides that the refractive water writes after the surface's own targets, over those of the guides pass: the
  /// specular albedo, the normal with the roughness, and the length of the reflected ray.
  pub(crate) const GUIDES: [wgpu::TextureFormat; 3] = [
    RayGuidesPass::SPECULAR_ALBEDO,
    RayGuidesPass::NORMALS,
    RayGuidesPass::HIT_DISTANCE,
  ];
  /// Bytes a sample of the guided surface's targets, by WebGPU's count. WebGPU's default limit is 32, and D3D12 and
  /// Vulkan devices allow 64 and more.
  pub(crate) const GUIDED_BYTES: u32 = 38;

  /// Creates the pipelines from `static/water` (the depths, the sky-reflecting surface and the flat colour one),
  /// `static/water_refractive` (the refractive surface) and `static/water_reflection` (its reflection and resolve).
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
      sky_reflection: source.get_render_pipeline(
        &Self::describe("water", "static/water", &layouts.list_with(&layouts.sky_reflection))
          .with_fragment("fs_water")
          .with_targets(targets.clone()),
      )?,
      flat_color: source.get_render_pipeline(
        &Self::describe(
          "water flat color",
          "static/water",
          &layouts.list_with(&layouts.sky_reflection),
        )
        .with_fragment("fs_water_flat_color")
        .with_targets(targets.clone()),
      )?,
      refractive: source.get_render_pipeline(
        &Self::describe("water refractive", "static/water_refractive", &refractive)
          .with_fragment("fs_water_refractive")
          .with_targets(targets.clone()),
      )?,
      refractive_guided: (source.device.limits().max_color_attachment_bytes_per_sample >= Self::GUIDED_BYTES)
        .then(|| {
          // The refractive water replaces the guides where it is drawn.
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

  /// Describes a pipeline that draws the water's batches with `module`, testing the depth without writing it.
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

  /// Returns the targets of a surface: blended over the scene and the distortion, and replacing the motion, so the
  /// resolve does not reproject the water by the ground under it.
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
