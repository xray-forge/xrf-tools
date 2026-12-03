use xrf_error::XrfResult;
use xrf_renderer_core::{PassParameters, RasterContext, RenderPipelineDescription};

use crate::feature::image::bloom::mip_chain::mip_chain_bloom_parameters::MipChainBloomParameters;
use crate::feature::image::bloom::mip_chain::mip_chain_bloom_stage::MipChainBloomStage;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::view::view_binding::ViewBinding;

/// The mip-chain bloom, in place of the engine's: the finished scene blurred to half its size, its bright parts and
/// self-lit surfaces built from that, halved six times and doubled back with each halving added, then tonemapped into
/// what the present screens over the frame. Its pipelines come from the pipeline cache, one a stage.
pub(crate) struct MipChainBloomPass {
  layout: wgpu::BindGroupLayout,
  view_layout: wgpu::BindGroupLayout,
  /// `smp_rtlinear`: filtered, clamped to the edge.
  sampler: wgpu::Sampler,
}

impl MipChainBloomPass {
  /// The half-size blur's targets: eight bits a channel, as the engine's blur targets are.
  pub(crate) const BLURRED: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
  /// Every other target: half floats, as the engine's bloom targets are.
  pub(crate) const BLOOM: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

  const MODULE: &'static str = "frame/mip_chain_bloom";

  pub(crate) const BLUR_PASSES: [&'static str; 2] = ["mip_chain bloom blur across", "mip_chain bloom blur down"];
  pub(crate) const BUILD_PASS: &'static str = "mip_chain bloom build";
  /// Each halving, by the size it draws: the first blurs at half the frame's size, the last draws a sixty-fourth.
  pub(crate) const HALVE_PASSES: [&'static str; 6] = [
    "mip_chain bloom down 2",
    "mip_chain bloom down 4",
    "mip_chain bloom down 8",
    "mip_chain bloom down 16",
    "mip_chain bloom down 32",
    "mip_chain bloom down 64",
  ];
  /// Each doubling, by the size it draws, from the thirty-second back to half the frame's size.
  pub(crate) const DOUBLE_PASSES: [&'static str; 5] = [
    "mip_chain bloom up 32",
    "mip_chain bloom up 16",
    "mip_chain bloom up 8",
    "mip_chain bloom up 4",
    "mip_chain bloom up 2",
  ];
  pub(crate) const FINISH_PASS: &'static str = "mip_chain bloom finish";

  pub(crate) fn new(device: &wgpu::Device, view_layout: &wgpu::BindGroupLayout) -> Self {
    Self {
      layout: MipChainBloomParameters::create_layout(device),
      view_layout: view_layout.clone(),
      sampler: device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("mip_chain bloom"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
      }),
    }
  }

  /// Its pipelines, one a stage at the stage's index: a triangle over the target, the view's bind group then the
  /// stage's, into the half-size blur's format or the bloom's.
  pub(crate) fn describe_pipelines(&self) -> [RenderPipelineDescription; MipChainBloomStage::COUNT] {
    let describe = |label: &'static str, fragment: &'static str, format: wgpu::TextureFormat| {
      RenderPipelineDescription::new(label, Self::MODULE, "vs_fullscreen")
        .with_fragment(fragment)
        .with_bind_group_layouts(&[Some(&self.view_layout), Some(&self.layout)])
        .with_target(wgpu::ColorTargetState::from(format))
    };

    [
      describe("mip_chain bloom blur", "fs_bloom_blur", Self::BLURRED),
      describe("mip_chain bloom build", "fs_bloom_build", Self::BLOOM),
      describe("mip_chain bloom halve", "fs_bloom_halve", Self::BLOOM),
      describe("mip_chain bloom double", "fs_bloom_double", Self::BLOOM),
      describe("mip_chain bloom finish", "fs_bloom_finish", Self::BLOOM),
    ]
  }

  /// Its pipelines as `describe_pipelines` lists them, asked of the cache.
  ///
  /// # Errors
  ///
  /// Returns the first stage's error where a module cannot be composed or wgpu refuses it.
  pub(crate) fn get_pipelines(
    &self,
    source: PipelineSource<'_>,
  ) -> XrfResult<[wgpu::RenderPipeline; MipChainBloomStage::COUNT]> {
    let [blur, build, halve, double, finish] = self
      .describe_pipelines()
      .map(|description| source.get_render_pipeline(&description));

    Ok([blur?, build?, halve?, double?, finish?])
  }

  /// The sampler its stages read with, which their parameters bind.
  pub(crate) fn get_sampler(&self) -> &wgpu::Sampler {
    &self.sampler
  }

  /// Draws one of its stages with the stage's `pipeline` into the target the pass draws into.
  pub(crate) fn record(
    &self,
    context: &mut RasterContext<'_>,
    view: &ViewBinding,
    pipeline: &wgpu::RenderPipeline,
    parameters: &MipChainBloomParameters<'_>,
  ) {
    context.bind(parameters);

    let pass: &mut wgpu::RenderPass<'static> = context.get_pass();

    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, &view.bind_group, &[]);
    pass.draw(0..3, 0..1);
  }
}
