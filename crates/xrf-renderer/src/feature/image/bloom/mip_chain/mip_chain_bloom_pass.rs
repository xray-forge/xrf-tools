use xrf_error::XrfResult;
use xrf_renderer_core::{PassParameters, RasterContext, RenderPipelineDescription};

use crate::feature::image::bloom::mip_chain::mip_chain_bloom_parameters::MipChainBloomParameters;
use crate::feature::image::bloom::mip_chain::mip_chain_bloom_stage::MipChainBloomStage;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::view::view_binding::ViewBinding;

/// Mip-chain bloom, an alternative to the engine's, with one cached pipeline per stage.
///
/// The finished scene is blurred at half size, its bright parts and self-lit surfaces are extracted, halved six times
/// and doubled back with each halving added, then tonemapped for the present pass to screen over the frame.
pub(crate) struct MipChainBloomPass {
  layout: wgpu::BindGroupLayout,
  view_layout: wgpu::BindGroupLayout,
  /// Sampler `smp_rtlinear`: filtered, clamped to the edge.
  sampler: wgpu::Sampler,
}

impl MipChainBloomPass {
  /// Format of the half-size blur's targets, 8 bits a channel as in the engine's blur.
  pub(crate) const BLURRED: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
  /// Format of all other targets, half floats as in the engine's bloom.
  pub(crate) const BLOOM: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

  const MODULE: &'static str = "frame/mip_chain_bloom";

  pub(crate) const BLUR_PASSES: [&'static str; 2] = ["mip_chain bloom blur across", "mip_chain bloom blur down"];
  pub(crate) const BUILD_PASS: &'static str = "mip_chain bloom build";
  /// Pass names of the halvings, from half the frame's size to a sixty-fourth.
  pub(crate) const HALVE_PASSES: [&'static str; 6] = [
    "mip_chain bloom down 2",
    "mip_chain bloom down 4",
    "mip_chain bloom down 8",
    "mip_chain bloom down 16",
    "mip_chain bloom down 32",
    "mip_chain bloom down 64",
  ];
  /// Pass names of the doublings, from a thirty-second of the frame's size to half.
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

  /// Describes the pipelines by stage index: a full-screen triangle with the view's and the stage's bind groups, into
  /// the half-size blur's format or the bloom's.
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

  /// Returns the pipelines of `describe_pipelines` from the cache.
  ///
  /// # Errors
  ///
  /// Returns the first stage's error when a module does not compose or wgpu refuses it.
  pub(crate) fn get_pipelines(
    &self,
    source: PipelineSource<'_>,
  ) -> XrfResult<[wgpu::RenderPipeline; MipChainBloomStage::COUNT]> {
    let [blur, build, halve, double, finish] = self
      .describe_pipelines()
      .map(|description| source.get_render_pipeline(&description));

    Ok([blur?, build?, halve?, double?, finish?])
  }

  /// Returns the sampler the stages read with.
  pub(crate) fn get_sampler(&self) -> &wgpu::Sampler {
    &self.sampler
  }

  /// Draws one stage with its `pipeline` into the pass's target.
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
