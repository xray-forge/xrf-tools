use xrf_error::XrfResult;
use xrf_renderer_contract::StaticLayout;
use xrf_renderer_core::{
  ComputeContext, ComputePipelineDescription, PassParameters, PipelineSet, RasterContext, RenderPipelineDescription,
};

use crate::feature::effects::translucency::glass::glass_copy_dispatch_parameters::GlassCopyDispatchParameters;
use crate::feature::effects::translucency::glass::glass_copy_parameters::GlassCopyParameters;
use crate::feature::effects::translucency::glass::glass_copy_permutation::GlassCopyPermutation;
use crate::feature::effects::translucency::glass::glass_parameters::GlassParameters;
use crate::feature::effects::translucency::translucency_pass::TranslucencyPass;
use crate::feature::scene::statics::draw::static_layout_bindings::StaticLayoutBindings;
use crate::feature::weather::sky::sky_parameters::SkyParameters;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::scene::static_scene::draw::static_batch::StaticBatch;
use crate::scene::static_scene::surface::static_surface_pass::StaticSurfacePass;

/// Draws a viewport's visible refractive glass over the frame, from a copy taken just before: the refracted background,
/// the sky reflected by the fresnel and the sun's highlight. It writes the result whole instead of blending, and tests
/// against the G-buffer's depth without writing it, as the translucent surfaces do.
///
/// The copy is taken only where the cull lists glass to draw, so glass hidden by nearer surfaces costs no copy.
pub(crate) struct GlassPass {
  layout: wgpu::BindGroupLayout,
  layouts: [wgpu::BindGroupLayout; 4],
  /// Pipeline of each layout, in `StaticLayout::ALL` order.
  pipelines: PipelineSet<Vec<wgpu::RenderPipeline>>,
  /// Bind group layouts, then pipelines, of the copy's dispatch and of the copy.
  copy_layouts: [wgpu::BindGroupLayout; 2],
  copy_pipelines: PipelineSet<GlassCopyPipelines>,
  /// Sampler of the frame's copy, filtering and clamped to the edge.
  scene_sampler: wgpu::Sampler,
}

impl GlassPass {
  /// Bind group index of the sky.
  const SKY_GROUP: u32 = 4;

  /// # Errors
  ///
  /// Returns an error when the shader does not compose or compile.
  pub(crate) fn new(
    source: PipelineSource<'_>,
    view_layout: &wgpu::BindGroupLayout,
    scene_layout: &wgpu::BindGroupLayout,
    texture_layout: &wgpu::BindGroupLayout,
    sky_layout: &wgpu::BindGroupLayout,
  ) -> XrfResult<Self> {
    let device: &wgpu::Device = source.device;

    let layout: wgpu::BindGroupLayout = GlassParameters::create_layout(device);
    let copy_layouts: [wgpu::BindGroupLayout; 2] = [
      GlassCopyDispatchParameters::create_layout(device),
      GlassCopyParameters::create_layout(device),
    ];
    let layouts: [wgpu::BindGroupLayout; 4] = [
      view_layout.clone(),
      scene_layout.clone(),
      texture_layout.clone(),
      sky_layout.clone(),
    ];

    Ok(Self {
      pipelines: PipelineSet::new(source.cache, Self::create_pipelines(source, &layouts, &layout)?),
      copy_pipelines: PipelineSet::new(source.cache, Self::create_copy_pipelines(source, &copy_layouts)?),
      copy_layouts,
      layouts,
      scene_sampler: device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("glass scene"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
      }),
      layout,
    })
  }

  pub(crate) fn get_scene_sampler(&self) -> &wgpu::Sampler {
    &self.scene_sampler
  }

  /// Rebuilds the pipelines after a shader library reload (`PipelineSet::refresh`), keeping the old ones when it fails.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    if let Err(error) = self.pipelines.refresh(source.cache, || {
      Self::create_pipelines(source, &self.layouts, &self.layout)
    }) {
      log::error!("Glass rejected, drawing with the last one: {error}");
    }

    if let Err(error) = self
      .copy_pipelines
      .refresh(source.cache, || Self::create_copy_pipelines(source, &self.copy_layouts))
    {
      log::error!("Glass copy rejected, copying with the last one: {error}");
    }
  }

  /// Sizes the copy's dispatch from the cull's glass lists: the whole frame where any glass draws, else nothing.
  pub(crate) fn record_copy_dispatch(
    &self,
    context: &mut ComputeContext<'_>,
    parameters: &GlassCopyDispatchParameters,
  ) {
    context.bind(parameters);

    let pass: &mut wgpu::ComputePass<'static> = context.get_pass();

    pass.set_pipeline(&self.copy_pipelines.dispatch);
    pass.dispatch_workgroups(1, 1, 1);
  }

  /// Copies the frame for the glass to refract, by the dispatch sized before it.
  pub(crate) fn record_copy(
    &self,
    context: &mut ComputeContext<'_>,
    parameters: &GlassCopyParameters,
    dispatch: &wgpu::Buffer,
  ) {
    context.bind(parameters);

    let pass: &mut wgpu::ComputePass<'static> = context.get_pass();

    pass.set_pipeline(&self.copy_pipelines.copy);
    pass.dispatch_workgroups_indirect(dispatch, 0);
  }

  /// Draws every layout's glass list of each argument buffer, unsorted and strictly sorted surfaces alike. Each reads
  /// the frame's copy, so none depends on what another drew.
  pub(crate) fn record(
    &self,
    context: &mut RasterContext<'_>,
    StaticLayoutBindings {
      view,
      layouts,
      textures,
    }: StaticLayoutBindings<'_>,
    glass: &GlassParameters<'_>,
    sky: &SkyParameters<'_>,
    args: &[&wgpu::Buffer],
  ) {
    context.bind(glass);
    context.bind_at(Self::SKY_GROUP, sky);
    context.get_pass().set_bind_group(0, &view.bind_group, &[]);
    context.get_pass().set_bind_group(1, textures, &[]);

    for (layout, pipeline) in StaticLayout::ALL.into_iter().zip(self.pipelines.iter()) {
      let list: u32 = StaticBatch::get_pass_list(layout, StaticSurfacePass::Glass);

      context.bind(&layouts[layout.get_index()]);
      context.get_pass().set_pipeline(pipeline);

      for args in args {
        context
          .get_pass()
          .draw_indirect(args, StaticBatch::get_list_args_offset(list));
      }
    }
  }

  /// Creates the pipelines of the copy's dispatch, over each layout's glass list, and of the copy.
  fn create_copy_pipelines(
    source: PipelineSource<'_>,
    [dispatch_layout, copy_layout]: &[wgpu::BindGroupLayout; 2],
  ) -> XrfResult<GlassCopyPipelines> {
    let list = |layout: StaticLayout| StaticBatch::get_pass_list(layout, StaticSurfacePass::Glass);
    let permutation: GlassCopyPermutation = GlassCopyPermutation {
      glass_list_baked: list(StaticLayout::Baked),
      glass_list_tree: list(StaticLayout::Tree),
      glass_list_model: list(StaticLayout::Model),
    };

    Ok(GlassCopyPipelines {
      dispatch: source.get_compute_pipeline(
        &ComputePipelineDescription::new(
          "glass copy dispatch",
          GlassCopyPermutation::MODULE,
          "cs_glass_copy_dispatch",
        )
        .with_permutation(&permutation)
        .with_bind_group_layouts(&[Some(dispatch_layout)]),
      )?,
      copy: source.get_compute_pipeline(
        &ComputePipelineDescription::new("glass copy", "frame/glass_copy", "cs_glass_copy")
          .with_bind_group_layouts(&[Some(copy_layout)]),
      )?,
    })
  }

  fn create_pipelines(
    source: PipelineSource<'_>,
    [view_layout, scene_layout, texture_layout, sky_layout]: &[wgpu::BindGroupLayout; 4],
    layout: &wgpu::BindGroupLayout,
  ) -> XrfResult<Vec<wgpu::RenderPipeline>> {
    let bind_group_layouts: [Option<&wgpu::BindGroupLayout>; 5] = [
      Some(view_layout),
      Some(texture_layout),
      Some(scene_layout),
      Some(layout),
      Some(sky_layout),
    ];

    StaticLayout::ALL
      .into_iter()
      .map(|layout| {
        source.get_render_pipeline(
          &RenderPipelineDescription::new("glass", "static/glass", layout.get_vertex_entry())
            .with_fragment("fs_glass")
            .with_bind_group_layouts(&bind_group_layouts)
            .with_primitive(wgpu::PrimitiveState {
              front_face: wgpu::FrontFace::Ccw,
              cull_mode: Some(wgpu::Face::Back),
              ..Default::default()
            })
            .with_depth_stencil(wgpu::DepthStencilState {
              format: ViewTargets::DEPTH,
              depth_write_enabled: Some(false),
              depth_compare: Some(wgpu::CompareFunction::GreaterEqual),
              stencil: Default::default(),
              bias: TranslucencyPass::DEPTH_BIAS,
            })
            .with_target(ViewTargets::SCENE.into()),
        )
      })
      .collect()
  }
}

/// Pipelines of the glass copy: the sizing of its dispatch, and the copy.
struct GlassCopyPipelines {
  dispatch: wgpu::ComputePipeline,
  copy: wgpu::ComputePipeline,
}
