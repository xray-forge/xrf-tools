use xrf_error::XrfResult;
use xrf_renderer_contract::RENDER_MAX_SHADOW_FILTER;
use xrf_renderer_core::{PassParameters, PipelineSet, RasterContext};

use crate::feature::lighting::sun::sun_draw::SunDraw;
use crate::feature::lighting::sun::sun_filter_permutation::SunFilterPermutation;
use crate::feature::lighting::sun::sun_parameters::SunParameters;
use crate::feature::tracing::sun_trace::sun_trace_pass::SunTracePass;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::build::fullscreen_pipeline::create_fullscreen_pipeline_with;
use crate::pass::build::pass_build::PassBuild;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::texture::texel::create_texel;

/// Lights a viewport's G-buffer with the sun, through its cascades or its traced shadow, into the frame's light.
///
/// It clears the light first, and writes the share of the sun reaching each pixel beside it.
pub(crate) struct SunPass {
  layout: wgpu::BindGroupLayout,
  /// Lit texel bound where the sun's shadow is not traced.
  untraced: wgpu::TextureView,
  /// Comparison sampler of the cascades' maps, clamped at their edges.
  ///
  /// It reads lit where the reference, in reversed depth, is no nearer the sun than the texel.
  compare: wgpu::Sampler,
  view_layout: wgpu::BindGroupLayout,
  /// Pipelines by the filter's reach in texels, so their loops compile to that count.
  pipelines: PipelineSet<[SunPipelines; Self::REACHES]>,
}

/// The sun's pipelines at one filter reach: shadowed by the cascades, blended or dithered into each other, or by the
/// traced shadow, each by the engine's light or split into the shared BRDF's diffuse and coloured specular.
struct SunPipelines {
  blended: wgpu::RenderPipeline,
  dithered: wgpu::RenderPipeline,
  traced: wgpu::RenderPipeline,
  split_blended: wgpu::RenderPipeline,
  split_dithered: wgpu::RenderPipeline,
  split_traced: wgpu::RenderPipeline,
}

impl SunPipelines {
  fn get(&self, draw: SunDraw) -> &wgpu::RenderPipeline {
    match (draw.is_split, draw.is_traced, draw.is_dithered) {
      (false, true, _) => &self.traced,
      (false, false, false) => &self.blended,
      (false, false, true) => &self.dithered,
      (true, true, _) => &self.split_traced,
      (true, false, false) => &self.split_blended,
      (true, false, true) => &self.split_dithered,
    }
  }
}

impl SunPass {
  /// Format of the share of the sun reaching a pixel, past its shadow, its contact shadow and its relief.
  pub(crate) const SEEN_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R8Unorm;

  /// Count of filter reaches with pipelines, from zero to the settings' widest.
  const REACHES: usize = RENDER_MAX_SHADOW_FILTER as usize + 1;

  /// Returns the lit texel bound where the sun's shadow is not traced.
  pub(crate) fn get_untraced(&self) -> &wgpu::TextureView {
    &self.untraced
  }

  /// Returns the comparison sampler of the cascades' maps.
  pub(crate) fn get_compare(&self) -> &wgpu::Sampler {
    &self.compare
  }

  /// # Errors
  ///
  /// Returns an error when the shader does not compose or compile.
  pub(crate) fn new(
    queue: &wgpu::Queue,
    source: PipelineSource<'_>,
    view_layout: &wgpu::BindGroupLayout,
  ) -> XrfResult<Self> {
    let device: &wgpu::Device = source.device;

    let layout: wgpu::BindGroupLayout = SunParameters::create_layout(device);

    Ok(Self {
      untraced: create_texel(device, queue, "sun untraced", SunTracePass::FORMAT, &[u8::MAX]),
      compare: device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("sun shadow compare"),
        compare: Some(wgpu::CompareFunction::GreaterEqual),
        ..Default::default()
      }),
      pipelines: PipelineSet::new(source.cache, Self::create_pipelines(source, view_layout, &layout)?),
      view_layout: view_layout.clone(),
      layout,
    })
  }

  /// Rebuilds the pipelines after a shader library reload (`PipelineSet::refresh`), keeping the last ones when the
  /// rebuild fails.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    if let Err(error) = self.pipelines.refresh(source.cache, || {
      Self::create_pipelines(source, &self.view_layout, &self.layout)
    }) {
      log::error!("Sun rejected, lighting with the last one: {error}");
    }
  }

  /// Draws the sun over the G-buffer into the pass's light target, as `draw` says.
  ///
  /// A split draw writes the specular into the pass's third target.
  pub(crate) fn record(
    &self,
    context: &mut RasterContext<'_>,
    view: &ViewBinding,
    parameters: &SunParameters<'_>,
    draw: SunDraw,
  ) {
    context.bind(parameters);

    let pass: &mut wgpu::RenderPass<'static> = context.get_pass();

    pass.set_pipeline(self.pipelines[(draw.filter_reach as usize).min(Self::REACHES - 1)].get(draw));
    pass.set_bind_group(0, &view.bind_group, &[]);
    pass.draw(0..3, 0..1);
  }

  /// Creates the pipelines of every filter reach in parallel, each reach on its own thread.
  fn create_pipelines(
    source: PipelineSource<'_>,
    view_layout: &wgpu::BindGroupLayout,
    layout: &wgpu::BindGroupLayout,
  ) -> XrfResult<[SunPipelines; Self::REACHES]> {
    // The light, the share of the sun seen, then the split specular.
    let targets: [Option<wgpu::ColorTargetState>; 3] = [
      Some(ViewTargets::LIGHT.into()),
      Some(Self::SEEN_FORMAT.into()),
      Some(ViewTargets::LIGHT.into()),
    ];
    let create = |entry: &'static str, drawn: usize, reach: i32, is_dithered: bool| {
      let permutation: SunFilterPermutation = SunFilterPermutation {
        sun_filter_reach: reach,
        is_sun_cascade_dithered: is_dithered,
      };

      create_fullscreen_pipeline_with(
        source,
        SunFilterPermutation::MODULE,
        entry,
        &permutation,
        &[Some(view_layout), Some(layout)],
        &targets[..drawn],
      )
    };
    let create_reaching = |reach: i32| -> XrfResult<SunPipelines> {
      Ok(SunPipelines {
        blended: create("fs_sun", 2, reach, false)?,
        dithered: create("fs_sun", 2, reach, true)?,
        traced: create("fs_sun_traced", 2, reach, false)?,
        split_blended: create("fs_sun_split", 3, reach, false)?,
        split_dithered: create("fs_sun_split", 3, reach, true)?,
        split_traced: create("fs_sun_split_traced", 3, reach, false)?,
      })
    };

    // Compiled first, or each thread would compile it for itself.
    source
      .cache
      .get_module(source.device, &source, SunFilterPermutation::MODULE)?;

    std::thread::scope(|threads| {
      let reaches = [0, 1, 2, 3].map(|reach| threads.spawn(move || create_reaching(reach)));
      let [none, one, two, three] = reaches.map(PassBuild::join);

      Ok([none?, one?, two?, three?])
    })
  }
}
