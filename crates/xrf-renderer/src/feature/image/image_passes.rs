use xrf_error::XrfResult;

use crate::feature::image::antialiasing::fxaa_pass::FxaaPass;
use crate::feature::image::antialiasing::smaa_pass::SmaaPass;
use crate::feature::image::bloom::bloom_pass::BloomPass;
use crate::feature::image::bloom::mip_chain::mip_chain_bloom_pass::MipChainBloomPass;
use crate::feature::image::camera::camera_effects_pass::CameraEffectsPass;
use crate::feature::image::exposure::exposure_pass::ExposurePass;
use crate::feature::image::meter::meter_pass::MeterPass;
use crate::feature::image::resolve::fsr::fsr_pass::FsrPass;
use crate::feature::image::resolve::temporal::temporal_pass::TemporalPass;
use crate::feature::image::resolve::upscale::upscale_pass::UpscalePass;
use crate::pass::build::pass_build::PassBuild;
use crate::pass::build::pipeline_source::PipelineSource;
#[cfg(test)]
use crate::shader::generated_modules::GeneratedModules;

/// Passes that turn the lit frame into the shown image: bloom, antialiasing, temporal resolves, upscaling, camera
/// effects, exposure and the spot meter.
pub(crate) struct ImagePasses {
  pub bloom: BloomPass,
  pub mip_chain_bloom: MipChainBloomPass,
  pub fxaa: FxaaPass,
  /// `None` when the lookup textures could not be read, and FXAA is used instead.
  pub smaa: Option<SmaaPass>,
  pub temporal: TemporalPass,
  pub fsr: FsrPass,
  pub upscale: UpscalePass,
  pub camera_effects: CameraEffectsPass,
  pub exposure: ExposurePass,
  pub meter: MeterPass,
}

impl ImagePasses {
  /// Builds every pass in parallel, each on its own thread.
  ///
  /// The camera effects' pipelines are also built here, so turning one on does not compile them on the render thread;
  /// the mip-chain bloom's are created on demand.
  ///
  /// # Errors
  ///
  /// Returns an error when a pass's shaders do not compose or compile.
  pub(crate) fn new(build: PassBuild<'_>) -> XrfResult<Self> {
    let PassBuild {
      source, queue, view, ..
    } = build;

    std::thread::scope(|threads| {
      let bloom = threads.spawn(move || BloomPass::new(source));
      let fxaa = threads.spawn(move || FxaaPass::new(source));
      let smaa = threads.spawn(move || SmaaPass::new(queue, source));
      let temporal = threads.spawn(move || TemporalPass::new(source, view));
      let fsr = threads.spawn(move || FsrPass::new(source));
      let upscale = threads.spawn(move || UpscalePass::new(source));
      let exposure = threads.spawn(move || ExposurePass::new(source));
      let meter = threads.spawn(move || MeterPass::new(source, view));
      let camera_effects = threads.spawn(move || -> XrfResult<CameraEffectsPass> {
        let pass: CameraEffectsPass = CameraEffectsPass::new(source.device);

        source.warm(&pass.describe_pipelines())?;

        Ok(pass)
      });

      Ok(Self {
        bloom: PassBuild::join(bloom)?,
        mip_chain_bloom: MipChainBloomPass::new(source.device, view),
        fxaa: PassBuild::join(fxaa)?,
        smaa: PassBuild::join(smaa)
          .inspect_err(|error| log::error!("SMAA cannot be built, antialiasing as FXAA does instead: {error}"))
          .ok(),
        temporal: PassBuild::join(temporal)?,
        fsr: PassBuild::join(fsr)?,
        upscale: PassBuild::join(upscale)?,
        camera_effects: PassBuild::join(camera_effects)?,
        exposure: PassBuild::join(exposure)?,
        meter: PassBuild::join(meter)?,
      })
    })
  }

  /// Rebuilds the pipelines made stale by a shader reload; a pass whose rebuild fails keeps its last ones.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    self.bloom.refresh(source);
    self.fxaa.refresh(source);

    if let Some(smaa) = &mut self.smaa {
      smaa.refresh(source);
    }

    self.temporal.refresh(source);
    self.fsr.refresh(source);
    self.upscale.refresh(source);
    self.exposure.refresh(source);
    self.meter.refresh(source);
  }

  /// Declares the generated WGSL of the passes: the shared uniform structs and each module's bindings.
  ///
  /// # Errors
  ///
  /// Returns an error when passes that share a module declare one of its bindings differently.
  #[cfg(test)]
  pub(crate) fn declare_shaders(modules: &mut GeneratedModules) -> XrfResult<()> {
    use crate::feature::image::antialiasing::antialiasing_uniform::AntialiasingUniform;
    use crate::feature::image::antialiasing::fxaa_parameters::FxaaParameters;
    use crate::feature::image::antialiasing::smaa_parameters::SmaaParameters;
    use crate::feature::image::bloom::bloom_parameters::BloomParameters;
    use crate::feature::image::bloom::bloom_uniform::BloomUniform;
    use crate::feature::image::bloom::mip_chain::mip_chain_bloom_parameters::MipChainBloomParameters;
    use crate::feature::image::bloom::mip_chain::mip_chain_bloom_uniform::MipChainBloomUniform;
    use crate::feature::image::camera::camera_effects_parameters::CameraEffectsParameters;
    use crate::feature::image::camera::camera_effects_uniform::CameraEffectsUniform;
    use crate::feature::image::exposure::adaptation::exposure_state::ExposureState;
    use crate::feature::image::exposure::exposure_buffer::ExposureBuffer;
    use crate::feature::image::exposure::exposure_parameters::ExposureParameters;
    use crate::feature::image::exposure::exposure_uniform::ExposureUniform;
    use crate::feature::image::exposure::histogram::exposure_histogram_parameters::ExposureHistogramParameters;
    use crate::feature::image::exposure::histogram::exposure_histogram_uniform::ExposureHistogramUniform;
    use crate::feature::image::meter::meter_parameters::MeterParameters;
    use crate::feature::image::meter::meter_sample::MeterSample;
    use crate::feature::image::resolve::fsr::fsr_uniform::FsrUniform;
    use crate::feature::image::resolve::temporal::temporal_parameters::TemporalParameters;
    use crate::feature::image::resolve::temporal::temporal_uniform::TemporalUniform;
    use crate::feature::image::resolve::upscale::upscale_parameters::UpscaleParameters;
    use crate::feature::image::resolve::upscale::upscale_uniform::UpscaleUniform;

    modules
      .declare::<AntialiasingUniform>()
      .declare::<UpscaleUniform>()
      .declare::<BloomUniform>()
      .declare::<MipChainBloomUniform>()
      .declare::<ExposureUniform>()
      .declare::<ExposureBuffer>()
      .declare::<ExposureState>()
      .declare::<ExposureHistogramUniform>()
      .declare::<MeterSample>()
      .declare::<TemporalUniform>()
      .declare::<FsrUniform>()
      .declare::<CameraEffectsUniform>();
    modules
      .add::<UpscaleParameters>("generated/frame/upscale")?
      .add::<BloomParameters<'_>>("generated/frame/bloom")?
      .add::<MipChainBloomParameters<'_>>("generated/frame/mip_chain_bloom")?
      .add::<FxaaParameters<'_>>("generated/frame/fxaa")?
      .add::<SmaaParameters<'_>>("generated/frame/smaa")?
      .add::<ExposureParameters>("generated/frame/exposure")?
      .add::<ExposureHistogramParameters>("generated/frame/exposure_histogram")?
      .add::<MeterParameters>("generated/frame/meter")?
      .add::<CameraEffectsParameters<'_>>("generated/frame/camera_effects")?
      .add::<TemporalParameters<'_>>("generated/frame/temporal")?;

    Ok(())
  }
}
