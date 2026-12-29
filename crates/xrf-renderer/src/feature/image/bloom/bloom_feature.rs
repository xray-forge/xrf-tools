use xrf_engine_target::XrayEngine;
use xrf_renderer_contract::{
  RenderAppliedReport, RenderBloomMode, RenderBloomSettings, RenderMipChainBloomSettings, RenderViewOptions,
};
use xrf_renderer_core::{
  GraphColorAttachment, GraphDeclaration, GraphTexture, GraphTextureDescriptor, LazyPipeline, UniformBinding,
};

use crate::feature::image::bloom::bloom_filter::BloomFilter;
use crate::feature::image::bloom::bloom_parameters::BloomParameters;
use crate::feature::image::bloom::bloom_stage::BloomStage;
use crate::feature::image::bloom::bloom_uniform::BloomUniform;
use crate::feature::image::bloom::mip_chain::mip_chain_bloom_parameters::MipChainBloomParameters;
use crate::feature::image::bloom::mip_chain::mip_chain_bloom_pass::MipChainBloomPass;
use crate::feature::image::bloom::mip_chain::mip_chain_bloom_stage::MipChainBloomStage;
use crate::feature::image::bloom::mip_chain::mip_chain_bloom_uniform::MipChainBloomUniform;
use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;
use crate::feature::view::level_passes::LevelPasses;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::view::view_feature::ViewFeature;
use crate::frame::jitter_guard::JitterGuard;
use crate::frame::targets::view_target_handles::ViewTargetHandles;

/// Bloom of a view: the engine's, built and blurred at its fixed size, or the mip chain, built from the resolved image.
#[derive(Default)]
pub(crate) struct BloomFeature {
  /// Uniforms of the engine's build and its two blurs, when built: while shown, or under the mip-chain bloom when
  /// distortion blurs toward it.
  engine: Option<[BloomUniform; 3]>,
  /// Whether the present pass adds the engine's bloom this frame.
  is_engine_shown: bool,
  /// Settings of the mip-chain bloom, when it replaces the engine's.
  mip_chain: Option<RenderMipChainBloomSettings>,
  /// Pipelines of the mip-chain bloom, one per stage, created on first use.
  pipelines: LazyPipeline<[wgpu::RenderPipeline; 5]>,
}

impl BloomFeature {
  /// Selects this frame's bloom for a frame of `size` texels; none is drawn for an unlit or wireframe view.
  ///
  /// The mip-chain bloom's pipelines are requested when it draws and the cache has changed.
  pub(crate) fn prepare(
    &mut self,
    passes: LevelPasses<'_>,
    options: &RenderViewOptions,
    engine: XrayEngine,
    size: Option<(u32, u32)>,
  ) {
    let bloom: &RenderBloomSettings = &options.features.bloom;
    let size: Option<(u32, u32)> = size.filter(|_| options.mode.is_lit && !options.mode.is_wireframe);

    self.mip_chain = MipChainBloomUniform::for_view(options).filter(|_| size.is_some());

    if self.mip_chain.is_some() {
      let pass: &MipChainBloomPass = &passes.image.mip_chain_bloom;

      if let Err(error) = self
        .pipelines
        .ask(passes.pipelines.cache, || pass.get_pipelines(passes.pipelines))
      {
        log::error!("Mip-chain bloom rejected, blooming with the last one: {error}");
      }

      self.mip_chain = self.mip_chain.filter(|_| self.pipelines.get().is_some());
    }

    self.is_engine_shown = size.is_some() && bloom.is_enabled && self.mip_chain.is_none();
    self.engine = size
      .filter(|_| self.is_engine_shown || self.mip_chain.is_some())
      .map(|size| {
        let across: BloomFilter = BloomFilter {
          is_across: true,
          radius: bloom.radius,
          strength: bloom.strength,
          aspect: size.1 as f32 / size.0 as f32,
          is_one_sided: engine == XrayEngine::Extended,
        };

        [
          BloomUniform::build(bloom.threshold),
          BloomUniform::filter(across),
          BloomUniform::filter(BloomFilter {
            is_across: false,
            ..across
          }),
        ]
      });
  }

  /// Keeps the engine's bloom under the mip chain only when distortion may blur toward it, as `combine_2` does.
  ///
  /// Call it once every unit knows what it draws.
  pub(crate) fn keep_for_distortion(&mut self, is_blurring: bool) {
    if !self.is_engine_shown && !is_blurring {
      self.engine = None;
    }
  }

  /// Returns whether the present pass adds the engine's bloom this frame.
  pub(crate) fn is_engine_drawn(&self) -> bool {
    self.is_engine_shown && self.engine.is_some()
  }

  /// Returns whether the engine's bloom is built this frame, shown or only for the distortion's blur.
  pub(crate) fn is_engine_built(&self) -> bool {
    self.engine.is_some()
  }

  /// Returns whether the mip-chain bloom replaces the engine's this frame.
  pub(crate) fn is_mip_chain_drawn(&self) -> bool {
    self.mip_chain.is_some()
  }

  /// Writes the bloom shown this frame into `applied`, or none.
  pub(crate) fn describe(&self, applied: &mut RenderAppliedReport) {
    applied.bloom = if self.is_mip_chain_drawn() {
      Some(RenderBloomMode::MipChain)
    } else {
      self.is_engine_drawn().then_some(RenderBloomMode::Separable)
    };
  }

  /// Adds the mip-chain bloom of the resolved `image` and returns the texture the present pass screens over it, or
  /// `None` when it is not drawn.
  ///
  /// The stages are a half-size blur across and down, the build, six halvings, five doublings back to half size, and
  /// the finish. It is built after the resolve, since bloom of the unresolved frame would flicker with the jitter. All
  /// sizes, and the depth and marks it reads, are those of the drawn frame.
  pub(crate) fn add_mip_chain_passes<'a>(
    &'a self,
    GraphDeclaration { graph, runtime, .. }: GraphDeclaration<'_, 'a>,
    ViewRecord {
      passes,
      view,
      handles: targets,
      lit,
      ..
    }: ViewRecord<'a>,
    image: GraphTexture,
  ) -> Option<GraphTexture> {
    let frame: (u32, u32) = targets.size;
    let lighting: UniformBinding<LightingUniform> = lit.lighting;
    let settings: &RenderMipChainBloomSettings = self.mip_chain.as_ref()?;
    let pipelines: &[wgpu::RenderPipeline; 5] = self.pipelines.get()?;
    let pass: &'a MipChainBloomPass = &passes.image.mip_chain_bloom;
    let half_size: (u32, u32) = MipChainBloomUniform::get_level_size(frame, 1);
    let stage = |size: (u32, u32)| MipChainBloomUniform::new(size, frame, settings);
    let mut create = |label: &'static str, (width, height): (u32, u32), format: wgpu::TextureFormat| {
      graph.create_texture(GraphTextureDescriptor::new_2d(label, width, height, format))
    };
    let across: GraphTexture = create("mip_chain bloom across", half_size, MipChainBloomPass::BLURRED);
    let blurred: GraphTexture = create("mip_chain bloom blurred", half_size, MipChainBloomPass::BLURRED);
    let built: GraphTexture = create("mip_chain bloom built", half_size, MipChainBloomPass::BLOOM);
    // Targets of the halvings, from half the frame's size, then of the doublings, back up to half size.
    let halved: Vec<(GraphTexture, (u32, u32))> = (1..=MipChainBloomUniform::LEVELS as u32)
      .map(|level| {
        let size: (u32, u32) = MipChainBloomUniform::get_level_size(frame, level);

        (create("mip_chain bloom halved", size, MipChainBloomPass::BLOOM), size)
      })
      .collect();
    let doubled: Vec<(GraphTexture, (u32, u32))> = (1..MipChainBloomUniform::LEVELS as u32)
      .rev()
      .map(|level| {
        let size: (u32, u32) = MipChainBloomUniform::get_level_size(frame, level);

        (create("mip_chain bloom doubled", size, MipChainBloomPass::BLOOM), size)
      })
      .collect();
    let finished: GraphTexture = create("mip_chain bloom", half_size, MipChainBloomPass::BLOOM);
    // Adds one stage with its pipeline, inputs, target and uniform.
    let mut add = |name: &'static str,
                   stage: MipChainBloomStage,
                   (source, coarser): (GraphTexture, GraphTexture),
                   written: GraphTexture,
                   uniform: MipChainBloomUniform| {
      let parameters: MipChainBloomParameters<'_> = MipChainBloomParameters {
        source,
        coarser,
        source_sampler: pass.get_sampler(),
        depth_target: targets.depth,
        material_target: targets.material,
        bloom: runtime.push_uniform(&uniform),
        lighting,
      };

      // The build reads fog depth and self-lit marks over the four drawn texels under each half-size texel; the other
      // stages share its layout and read neither.
      graph
        .add_raster_pass(name)
        .tag(JitterGuard::READS_DEPTH)
        .tag(JitterGuard::READS_MATERIAL)
        .parameters(&parameters)
        .color(GraphColorAttachment::new(
          written,
          wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
        ))
        .record(move |context| pass.record(context, view, &pipelines[stage.get_index()], &parameters));
    };

    add(
      MipChainBloomPass::BLUR_PASSES[0],
      MipChainBloomStage::Blur,
      (image, targets.nothing),
      across,
      stage(half_size).across().reading_scene(),
    );
    add(
      MipChainBloomPass::BLUR_PASSES[1],
      MipChainBloomStage::Blur,
      (across, targets.nothing),
      blurred,
      stage(half_size).down(),
    );
    add(
      MipChainBloomPass::BUILD_PASS,
      MipChainBloomStage::Prefilter,
      (blurred, targets.nothing),
      built,
      stage(half_size),
    );

    let mut source: GraphTexture = built;

    for (index, (target, size)) in halved.iter().enumerate() {
      add(
        MipChainBloomPass::HALVE_PASSES[index],
        MipChainBloomStage::Downsample,
        (source, targets.nothing),
        *target,
        stage(*size),
      );
      source = *target;
    }

    // The first doubling reads the smallest halving as both inputs; each later one reads the previous doubling and adds
    // the halving of its size.
    for (index, (target, size)) in doubled.iter().enumerate() {
      let coarser: GraphTexture = halved[halved.len() - 1 - index].0;

      add(
        MipChainBloomPass::DOUBLE_PASSES[index],
        MipChainBloomStage::Upsample,
        (source, coarser),
        *target,
        stage(*size),
      );
      source = *target;
    }

    add(
      MipChainBloomPass::FINISH_PASS,
      MipChainBloomStage::Finish,
      (source, targets.nothing),
      finished,
      stage(half_size),
    );

    Some(finished)
  }

  /// Adds the engine's bloom, when built: the high target is reduced into the first target, blurred across into the
  /// second and down back into the first.
  ///
  /// The high part holds the opaque surfaces, the sky and the volumetric light, drawn before the resolve. The build
  /// averages the whole footprint of each texel, so the jitter does not change its light.
  pub(crate) fn add_engine_passes<'a>(
    &self,
    GraphDeclaration { graph, runtime, .. }: GraphDeclaration<'_, 'a>,
    passes: LevelPasses<'a>,
    handles: ViewTargetHandles,
  ) {
    let Some(stages) = self.engine else {
      return;
    };

    for (stage, (read, written)) in BloomStage::ALL.into_iter().zip([
      (handles.high, handles.bloom[0]),
      (handles.bloom[0], handles.bloom[1]),
      (handles.bloom[1], handles.bloom[0]),
    ]) {
      let parameters: BloomParameters<'_> = BloomParameters {
        source: read,
        source_sampler: passes.image.bloom.get_sampler(),
        bloom: runtime.push_uniform(&stages[stage.get_index()]),
      };

      graph
        .add_raster_pass(stage.get_name())
        .parameters(&parameters)
        .color(GraphColorAttachment::new(
          written,
          wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
        ))
        .record(move |context| passes.image.bloom.record(context, stage, &parameters));
    }
  }
}

impl ViewFeature for BloomFeature {}
