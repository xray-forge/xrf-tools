use xrf_error::XrfResult;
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
use crate::scene::static_scene::geometry::vertex::static_layout::StaticLayout;
use crate::scene::static_scene::surface::static_surface_pass::StaticSurfacePass;

/// Draws a viewport's visible glass as the refractive glass draws it, over the frame and its copy taken just before:
/// what stands behind refracted, the sky reflected by the fresnel and the sun's highlight, written whole rather than
/// blended, tested against the G-buffer's depth as the translucent surfaces are, without writing it. The copy is taken
/// only where the cull lists glass to draw, so glass in the frustum that nearer surfaces hide costs no copy.
pub(crate) struct GlassPass {
  layout: wgpu::BindGroupLayout,
  layouts: [wgpu::BindGroupLayout; 4],
  /// One a layout, in `StaticLayout::ALL` order.
  pipelines: PipelineSet<Vec<wgpu::RenderPipeline>>,
  /// The copy's dispatch worked out and the copy itself: their groups, then their pipelines.
  copy_layouts: [wgpu::BindGroupLayout; 2],
  copy_pipelines: PipelineSet<GlassCopyPipelines>,
  /// Reads the frame's copy between its texels, clamped at its edges.
  scene_sampler: wgpu::Sampler,
}

impl GlassPass {
  /// Where its pipelines hold the sky's group.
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

  /// Makes its pipelines again where the shader library was reloaded since (`PipelineSet::refresh`), keeping
  /// the last ones where a reload is refused.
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

  /// Works out the copy's dispatch from the cull's glass lists: the whole frame where any glass draws, none where not.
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

  /// Copies the frame the glass refracts by the dispatch worked out before it.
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

  /// Draws the glass each argument buffer lists, every layout's run of the glass draw list, unsorted and strictly
  /// sorted surfaces alike: each reads the frame's copy, so none needs what another drew.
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

  /// The copy's dispatch, reading each layout's glass list, and the copy.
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

/// The glass copy's pipelines: its dispatch worked out, and the copy.
struct GlassCopyPipelines {
  dispatch: wgpu::ComputePipeline,
  copy: wgpu::ComputePipeline,
}
