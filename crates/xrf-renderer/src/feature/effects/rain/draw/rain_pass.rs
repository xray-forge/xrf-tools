use xrf_error::XrfResult;
use xrf_renderer_core::{
  ComputePipelineDescription, FrameGraph, GraphColorAttachment, GraphTexture, GraphTextureDescriptor, PassParameters,
  PipelineSet, RasterContext,
};

use crate::feature::effects::rain::draw::rain_counts::RainCounts;
use crate::feature::effects::rain::draw::rain_layouts::RainLayouts;
use crate::feature::effects::rain::draw::rain_parameters::RainParameters;
use crate::feature::effects::rain::draw::rain_pipelines::RainPipelines;
use crate::feature::effects::rain::drops::rain_blur_parameters::RainBlurParameters;
use crate::feature::effects::rain::drops::rain_blur_pipelines::RainBlurPipelines;
use crate::feature::effects::rain::drops::rain_drop_maps::RainDropMaps;
use crate::feature::effects::rain::drops::rain_look_parameters::RainLookParameters;
use crate::feature::effects::rain::rings::rain_rings::RainRings;
use crate::feature::effects::rain::rings::rain_rings_draw::RainRingsDraw;
use crate::feature::effects::rain::rings::rain_rings_reduce_parameters::RainRingsReduceParameters;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::view::view_binding::ViewBinding;

/// Draws the rain over a viewport's finished scene, as `RenderLast` does after the forward surfaces: the streaks, then
/// the splashes, blended by alpha and tested against the G-buffer's depth without writing it.
///
/// The refractive streaks draw after the temporal resolve instead, over a copy of the shown image, which they bend
/// blurred at an eighth of its size. That is after the frame's distortion, so the water's waves do not bend them. Where
/// they land, they draw rings that the water and the puddles ripple by.
pub(crate) struct RainPass {
  layout: wgpu::BindGroupLayout,
  reduce_layout: wgpu::BindGroupLayout,
  look_layout: wgpu::BindGroupLayout,
  blur_layout: wgpu::BindGroupLayout,
  view_layout: wgpu::BindGroupLayout,
  sampler: wgpu::Sampler,
  /// Sampler of the drop maps, anisotropic so a drop keeps the detail along its length however thin it is drawn.
  map_sampler: wgpu::Sampler,
  pipelines: PipelineSet<RainPipelines>,
  /// Reduction of the rings' first level into the rest.
  reduce: PipelineSet<wgpu::ComputePipeline>,
  blur: PipelineSet<RainBlurPipelines>,
  maps: RainDropMaps,
}

impl RainPass {
  /// Divisor of the image's size for the refractive drops' blurred copy, as for `rt_ssfx_rain`.
  pub(crate) const BLUR_SCALE: u32 = 8;

  /// Vertices of a near drop's rings, as `vs_ring` lays them out: the ring of this fall and of the last, each copied
  /// four times around the rings' tile, each copy a quad of two triangles.
  pub(crate) const RING_VERTICES: u32 = 2 * 4 * 6;

  /// Format of the shown image's copy under the refractive streaks, with the scene's own precision.
  pub(crate) const LAYER: wgpu::TextureFormat = ViewTargets::SCENE;

  /// # Errors
  ///
  /// Returns an error when the shader does not compose or compile.
  pub(crate) fn new(
    queue: &wgpu::Queue,
    source: PipelineSource<'_>,
    view_layout: &wgpu::BindGroupLayout,
    nothing: &wgpu::TextureView,
  ) -> XrfResult<Self> {
    let device: &wgpu::Device = source.device;

    let layout: wgpu::BindGroupLayout = RainParameters::create_layout(device);
    let look_layout: wgpu::BindGroupLayout = RainLookParameters::create_layout(device);
    let blur_layout: wgpu::BindGroupLayout = RainBlurParameters::create_layout(device);
    let reduce_layout: wgpu::BindGroupLayout = RainRingsReduceParameters::create_layout(device);

    Ok(Self {
      pipelines: PipelineSet::new(
        source.cache,
        RainPipelines::create(
          source,
          RainLayouts {
            view: view_layout,
            rain: &layout,
            look: &look_layout,
          },
        )?,
      ),
      blur: PipelineSet::new(source.cache, RainBlurPipelines::create(source, &blur_layout)?),
      reduce: PipelineSet::new(source.cache, Self::create_reduce(source, &reduce_layout)?),
      maps: RainDropMaps::new(device, queue, nothing),
      sampler: device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("rain"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        ..Default::default()
      }),
      // `smp_rtlinear` has no mips, so SSS's drops stay short dashes at any distance, where trilinear mips smear them
      // along the whole streak. Picking the mip along the streak and averaging across it keeps the dashes without their
      // flicker.
      map_sampler: device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("rain maps"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        anisotropy_clamp: 16,
        ..Default::default()
      }),
      view_layout: view_layout.clone(),
      layout,
      look_layout,
      blur_layout,
      reduce_layout,
    })
  }

  /// Rebuilds the pipelines after a shader library reload (`PipelineSet::refresh`), keeping the old ones when it fails.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    let drawn: XrfResult = self.pipelines.refresh(source.cache, || {
      RainPipelines::create(
        source,
        RainLayouts {
          view: &self.view_layout,
          rain: &self.layout,
          look: &self.look_layout,
        },
      )
    });
    let blurred: XrfResult = self
      .blur
      .refresh(source.cache, || RainBlurPipelines::create(source, &self.blur_layout));
    let reduced: XrfResult = self
      .reduce
      .refresh(source.cache, || Self::create_reduce(source, &self.reduce_layout));

    if let Err(error) = drawn.and(blurred).and(reduced) {
      log::error!("Rain rejected, falling with the last one: {error}");
    }
  }

  /// Returns the sampler of the streak, the splash and the blurred image.
  pub(crate) fn get_sampler(&self) -> &wgpu::Sampler {
    &self.sampler
  }

  /// Returns the maps of the refractive drops and splash.
  pub(crate) fn get_maps(&self) -> &RainDropMaps {
    &self.maps
  }

  /// Returns the sampler of the drop maps.
  pub(crate) fn get_map_sampler(&self) -> &wgpu::Sampler {
    &self.map_sampler
  }

  /// Declares the refractive drops' blur of `image`, of `size`, and returns the transient it writes, an eighth of the
  /// size across. It averages blocks of the image, then blurs them.
  pub(crate) fn add_blur<'a>(
    &'a self,
    graph: &mut FrameGraph<'a>,
    image: GraphTexture,
    size: (u32, u32),
  ) -> GraphTexture {
    let small: (u32, u32) = (size.0.div_ceil(Self::BLUR_SCALE), size.1.div_ceil(Self::BLUR_SCALE));
    let blocks: GraphTexture =
      self.add_fullscreen(&mut *graph, "rain refraction blocks", &self.blur.blocks, image, small);

    self.add_fullscreen(&mut *graph, "rain refraction", &self.blur.blur, blocks, small)
  }

  /// Declares a full copy of `image`, of `size`, for the refractive streaks to draw over, and returns it.
  pub(crate) fn add_layer<'a>(
    &'a self,
    graph: &mut FrameGraph<'a>,
    image: GraphTexture,
    size: (u32, u32),
  ) -> GraphTexture {
    self.add_fullscreen(&mut *graph, "rain layer", &self.blur.copy, image, size)
  }

  /// Declares the draw of the near refractive drops' rings into the first of `levels`, and its reduction into the rest
  /// in one dispatch.
  pub(crate) fn add_rings<'a>(
    &'a self,
    graph: &mut FrameGraph<'a>,
    view: &'a ViewBinding,
    parameters: RainParameters<'a>,
    RainRingsDraw { levels, size, near }: RainRingsDraw,
  ) {
    graph
      .add_raster_pass("rain rings")
      .color(GraphColorAttachment::new(levels[0], wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT)).with_mip_level(0))
      .parameters(&parameters)
      .record(move |context| {
        context.bind(&parameters);

        let pass: &mut wgpu::RenderPass<'static> = context.get_pass();

        pass.set_bind_group(0, &view.bind_group, &[]);
        pass.set_pipeline(&self.pipelines.rings);
        pass.draw(0..near * Self::RING_VERTICES, 0..1);
      });

    let reduce: RainRingsReduceParameters = RainRingsReduceParameters {
      rings_first: levels[0],
      rings_second: levels[1],
      rings_third: levels[2],
      rings_fourth: levels[3],
      rings_fifth: levels[4],
    };
    let groups: u32 = size / RainRings::BLOCK;

    graph
      .add_compute_pass("rain rings reduce")
      .parameters(&reduce)
      .record(move |context| {
        context.bind(&reduce);

        let pass: &mut wgpu::ComputePass<'static> = context.get_pass();

        pass.set_pipeline(&self.reduce);
        pass.dispatch_workgroups(groups, groups, 1);
      });
  }

  fn add_fullscreen<'a>(
    &'a self,
    graph: &mut FrameGraph<'a>,
    name: &'static str,
    pipeline: &'a wgpu::RenderPipeline,
    source: GraphTexture,
    (width, height): (u32, u32),
  ) -> GraphTexture {
    let target: GraphTexture = graph.create_texture(GraphTextureDescriptor::new_2d(name, width, height, Self::LAYER));
    let parameters: RainBlurParameters<'a> = RainBlurParameters {
      source,
      source_sampler: &self.sampler,
    };

    graph
      .add_raster_pass(name)
      .color(GraphColorAttachment::new(
        target,
        wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
      ))
      .parameters(&parameters)
      .record(move |context| {
        context.bind(&parameters);
        context.get_pass().set_pipeline(pipeline);
        context.get_pass().draw(0..3, 0..1);
      });

    target
  }

  /// Draws the engine's streaks and splashes into the scene, or with `look` only the refractive splashes, since the
  /// refractive streaks draw over the shown image. Splashes need a model with indices.
  pub(crate) fn record(
    &self,
    context: &mut RasterContext<'_>,
    view: &ViewBinding,
    parameters: &RainParameters<'_>,
    look: Option<&RainLookParameters<'_>>,
    counts: RainCounts,
  ) {
    let RainCounts {
      streaks,
      near,
      splash_indices,
    } = counts;
    context.bind(parameters);

    let (streak, splash): (Option<&wgpu::RenderPipeline>, &wgpu::RenderPipeline) = match look {
      Some(look) => {
        context.bind(look);

        (None, &self.pipelines.refractive_splashes)
      }
      None => (Some(&self.pipelines.streaks), &self.pipelines.splashes),
    };
    let pass: &mut wgpu::RenderPass<'static> = context.get_pass();

    pass.set_bind_group(0, &view.bind_group, &[]);

    if let Some(streak) = streak {
      pass.set_pipeline(streak);
      pass.draw(0..streaks * 6, 0..1);
    }

    if splash_indices > 0 {
      pass.set_pipeline(splash);
      pass.draw(0..near * splash_indices, 0..1);
    }
  }

  /// Draws the refractive streaks over the copy of the shown image.
  pub(crate) fn record_over(
    &self,
    context: &mut RasterContext<'_>,
    view: &ViewBinding,
    parameters: &RainParameters<'_>,
    look: &RainLookParameters<'_>,
    streaks: u32,
  ) {
    context.bind(parameters);
    context.bind(look);

    let pass: &mut wgpu::RenderPass<'static> = context.get_pass();

    pass.set_bind_group(0, &view.bind_group, &[]);
    pass.set_pipeline(&self.pipelines.refractive_streaks);
    pass.draw(0..streaks * 6, 0..1);
  }

  fn create_reduce(source: PipelineSource<'_>, layout: &wgpu::BindGroupLayout) -> XrfResult<wgpu::ComputePipeline> {
    source.get_compute_pipeline(
      &ComputePipelineDescription::new("rain rings reduce", "frame/rain_rings", "cs_reduce_rings")
        .with_bind_group_layouts(&[Some(layout)]),
    )
  }
}
