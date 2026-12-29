use xrf_error::XrfResult;
use xrf_renderer_core::{PassParameters, PipelineSet, RasterContext};

use crate::feature::lighting::bitmask::bitmask_search::BitmaskSearch;
use crate::feature::lighting::bitmask::vbao::vbao_gathering::VbaoGathering;
use crate::feature::lighting::bitmask::vbao::vbao_parameters::VbaoParameters;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::build::fullscreen_pipeline::create_fullscreen_pipeline_into;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::texture::texel::create_texel;

/// Visibility-bitmask search at half the frame's size: searched, accumulated into the view's histories, then filtered
/// into what combine reads.
pub(crate) struct VbaoPass {
  layout: wgpu::BindGroupLayout,
  view_layout: wgpu::BindGroupLayout,
  pipelines: PipelineSet<VbaoPipelines>,
  /// One texel, all visible with nothing drawn, bound in place of a missing history.
  empty: wgpu::TextureView,
}

/// Pipelines of the search and the accumulation, unlit and gathering light, of the filters by output, and of the
/// light's copy.
struct VbaoPipelines {
  search: wgpu::RenderPipeline,
  lit_search: wgpu::RenderPipeline,
  accumulate: wgpu::RenderPipeline,
  lit_accumulate: wgpu::RenderPipeline,
  filter: wgpu::RenderPipeline,
  lit_filter: wgpu::RenderPipeline,
  light_filter: wgpu::RenderPipeline,
  light_source: wgpu::RenderPipeline,
  points: wgpu::RenderPipeline,
}

impl VbaoPass {
  /// Shader module of the pipelines.
  const MODULE: &'static str = "frame/vbao";

  /// Format of the occlusion's and the light's histories.
  pub(crate) const HISTORY: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
  /// Format of the light copied, gathered and filtered: colour, then the distance along the view where a stage writes
  /// it.
  pub(crate) const LIGHT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
  /// Format of the view depths under the search's pixels.
  pub(crate) const POINTS: wgpu::TextureFormat = wgpu::TextureFormat::R32Float;
  pub(crate) const POINTS_PASS: &'static str = "vbao points";

  /// # Errors
  ///
  /// Returns an error when the shader does not compose or compile.
  pub(crate) fn new(
    queue: &wgpu::Queue,
    source: PipelineSource<'_>,
    view_layout: &wgpu::BindGroupLayout,
  ) -> XrfResult<Self> {
    let device: &wgpu::Device = source.device;

    let layout: wgpu::BindGroupLayout = VbaoParameters::create_layout(device);

    Ok(Self {
      pipelines: PipelineSet::new(source.cache, Self::create_pipelines(source, view_layout, &layout)?),
      view_layout: view_layout.clone(),
      empty: create_texel(
        device,
        queue,
        "vbao history empty",
        wgpu::TextureFormat::Rgba8Unorm,
        &[u8::MAX, 0, 0, 0],
      ),
      layout,
    })
  }

  /// Rebuilds the pipelines after a shader library reload (`PipelineSet::refresh`), keeping the last ones when the
  /// rebuild fails.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    if let Err(error) = self.pipelines.refresh(source.cache, || {
      Self::create_pipelines(source, &self.view_layout, &self.layout)
    }) {
      log::error!("VBAO rejected, searching with the last one: {error}");
    }
  }

  /// Returns the texel bound where there is no history.
  pub(crate) fn get_empty(&self) -> &wgpu::TextureView {
    &self.empty
  }

  /// Writes the view depth under each of the search's pixels, once for every sample that reads it.
  pub(crate) fn record_points(&self, context: &mut RasterContext<'_>, view: &ViewBinding, parameters: &VbaoParameters) {
    Self::draw(context, &self.pipelines.points, view, parameters);
  }

  /// Copies the light leaving the frame's surfaces, at the search's size.
  pub(crate) fn record_light_source(
    &self,
    context: &mut RasterContext<'_>,
    view: &ViewBinding,
    parameters: &VbaoParameters,
  ) {
    Self::draw(context, &self.pipelines.light_source, view, parameters);
  }

  /// Searches the frame's pixels into the pass's targets, gathering the light too when asked.
  pub(crate) fn record_search(
    &self,
    context: &mut RasterContext<'_>,
    gathering: VbaoGathering,
    view: &ViewBinding,
    parameters: &VbaoParameters,
  ) {
    let pipeline: &wgpu::RenderPipeline = match gathering {
      VbaoGathering::Light => &self.pipelines.lit_search,
      VbaoGathering::Occlusion => &self.pipelines.search,
    };

    Self::draw(context, pipeline, view, parameters);
  }

  /// Blends the search with the last frame's history into this frame's, the light's too when asked.
  pub(crate) fn record_accumulate(
    &self,
    context: &mut RasterContext<'_>,
    gathering: VbaoGathering,
    view: &ViewBinding,
    parameters: &VbaoParameters,
  ) {
    let pipeline: &wgpu::RenderPipeline = match gathering {
      VbaoGathering::Light => &self.pipelines.lit_accumulate,
      VbaoGathering::Occlusion => &self.pipelines.accumulate,
    };

    Self::draw(context, pipeline, view, parameters);
  }

  /// Filters the history, or the search alone, into the occlusion, the light, or both.
  pub(crate) fn record_filter(
    &self,
    context: &mut RasterContext<'_>,
    search: BitmaskSearch,
    view: &ViewBinding,
    parameters: &VbaoParameters,
  ) {
    let pipeline: &wgpu::RenderPipeline = match (search.is_occluding, search.is_lit) {
      (true, true) => &self.pipelines.lit_filter,
      (false, true) => &self.pipelines.light_filter,
      _ => &self.pipelines.filter,
    };

    Self::draw(context, pipeline, view, parameters);
  }

  fn draw(
    context: &mut RasterContext<'_>,
    pipeline: &wgpu::RenderPipeline,
    view: &ViewBinding,
    parameters: &VbaoParameters,
  ) {
    context.bind(parameters);

    let pass: &mut wgpu::RenderPass<'static> = context.get_pass();

    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, &view.bind_group, &[]);
    pass.draw(0..3, 0..1);
  }

  fn create_pipelines(
    source: PipelineSource<'_>,
    view_layout: &wgpu::BindGroupLayout,
    layout: &wgpu::BindGroupLayout,
  ) -> XrfResult<VbaoPipelines> {
    let module: &'static str = Self::MODULE;
    let layouts: [Option<&wgpu::BindGroupLayout>; 2] = [Some(view_layout), Some(layout)];
    let targets = |formats: &[wgpu::TextureFormat]| -> Vec<Option<wgpu::ColorTargetState>> {
      formats.iter().map(|it| Some((*it).into())).collect()
    };
    let create = |fragment: &'static str, formats: &[wgpu::TextureFormat]| -> XrfResult<wgpu::RenderPipeline> {
      create_fullscreen_pipeline_into(source, module, fragment, &layouts, &targets(formats))
    };
    let occluded: &[wgpu::TextureFormat] = &[ViewTargets::OCCLUSION];
    let lit: &[wgpu::TextureFormat] = &[ViewTargets::OCCLUSION, Self::LIGHT];
    Ok(VbaoPipelines {
      search: create("fs_search", occluded)?,
      lit_search: create("fs_search_lit", lit)?,
      accumulate: create("fs_accumulate", &[Self::HISTORY])?,
      lit_accumulate: create("fs_accumulate_lit", &[Self::HISTORY, Self::HISTORY])?,
      filter: create("fs_filter", occluded)?,
      lit_filter: create("fs_filter_lit", lit)?,
      light_filter: create("fs_filter_light", &[Self::LIGHT])?,
      light_source: create("fs_light_source", &[Self::LIGHT])?,
      points: create("fs_points", &[Self::POINTS])?,
    })
  }
}
