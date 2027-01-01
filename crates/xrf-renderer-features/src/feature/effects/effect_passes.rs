use xrf_error::XrfResult;

use crate::feature::effects::display_blend::display_blend_pass::DisplayBlendPass;
use crate::feature::effects::distort::distort_pass::DistortPass;
use crate::feature::effects::flares::draw::flare_pass::FlarePass;
use crate::feature::effects::lightning::lightning_pass::LightningPass;
use crate::feature::effects::particles::particle_pass::ParticlePass;
use crate::feature::effects::rain::draw::rain_pass::RainPass;
use crate::feature::effects::translucency::glass::glass_pass::GlassPass;
use crate::feature::effects::translucency::translucency_pass::TranslucencyPass;
use crate::pass::build::pass_build::PassBuild;
use crate::pass::build::pipeline_source::PipelineSource;
#[cfg(test)]
use crate::shader::generated_modules::GeneratedModules;

/// Passes that blend over the lit scene: the translucent surfaces, the glass, the particles and the conversion they
/// blend in, the distortion, the falling rain, the lightning and the sun's flares.
pub struct EffectPasses {
  pub translucency: TranslucencyPass,
  pub glass: GlassPass,
  pub particles: ParticlePass,
  pub display_blend: DisplayBlendPass,
  pub distort: DistortPass,
  pub rain: RainPass,
  pub lightning: LightningPass,
  pub flares: FlarePass,
}

impl EffectPasses {
  /// Builds every pass at once, each on its own thread.
  ///
  /// # Errors
  ///
  /// Returns an error when a pass's shaders do not compose or compile.
  pub fn new(build: PassBuild<'_>) -> XrfResult<Self> {
    let PassBuild {
      source,
      queue,
      view,
      scene,
      texture,
      sky,
      nothing,
    } = build;

    std::thread::scope(|threads| {
      let translucency = threads.spawn(move || TranslucencyPass::new(source, view, scene, texture, sky));
      let glass = threads.spawn(move || GlassPass::new(source, view, scene, texture, sky));
      let particles = threads.spawn(move || ParticlePass::new(source, view, texture));
      let display_blend = threads.spawn(move || DisplayBlendPass::new(source, view));
      let distort = threads.spawn(move || DistortPass::new(source, view));
      let rain = threads.spawn(move || RainPass::new(queue, source, view, nothing));
      let lightning = threads.spawn(move || LightningPass::new(source, view));
      let flares = threads.spawn(move || FlarePass::new(source, view));

      Ok(Self {
        translucency: PassBuild::join(translucency)?,
        glass: PassBuild::join(glass)?,
        particles: PassBuild::join(particles)?,
        display_blend: PassBuild::join(display_blend)?,
        distort: PassBuild::join(distort)?,
        rain: PassBuild::join(rain)?,
        lightning: PassBuild::join(lightning)?,
        flares: PassBuild::join(flares)?,
      })
    })
  }

  /// Rebuilds the pipelines a shader reload made stale; a pass keeps its old ones when its rebuild fails.
  pub fn refresh(&mut self, source: PipelineSource<'_>) {
    self.translucency.refresh(source);
    self.glass.refresh(source);
    self.particles.refresh(source);
    self.display_blend.refresh(source);
    self.distort.refresh(source);
    self.rain.refresh(source);
    self.lightning.refresh(source);
    self.flares.refresh(source);
  }

  /// Declares the generated WGSL of its passes: the structs their uniforms share, and each module's bindings.
  ///
  /// # Errors
  ///
  /// Returns an error when passes that share a module declare one of its bindings differently.
  #[cfg(test)]
  pub(crate) fn declare_shaders(modules: &mut GeneratedModules) -> XrfResult<()> {
    use crate::feature::effects::display_blend::display_blend_parameters::DisplayBlendParameters;
    use crate::feature::effects::distort::distort_parameters::DistortParameters;
    use crate::feature::effects::distort::distort_uniform::DistortUniform;
    use crate::feature::effects::flares::draw::flare_draw_parameters::FlareDrawParameters;
    use crate::feature::effects::flares::draw::flare_measure_parameters::FlareMeasureParameters;
    use crate::feature::effects::flares::draw::flare_texture_parameters::FlareTextureParameters;
    use crate::feature::effects::flares::flare_uniform::FlareUniform;
    use crate::feature::effects::lightning::lightning_parameters::LightningParameters;
    use crate::feature::effects::lightning::lightning_strike_uniform::LightningStrikeUniform;
    use crate::feature::effects::particles::particle_parameters::ParticleParameters;
    use crate::feature::effects::rain::draw::rain_parameters::RainParameters;
    use crate::feature::effects::rain::drops::rain_blur_parameters::RainBlurParameters;
    use crate::feature::effects::rain::drops::rain_look_parameters::RainLookParameters;
    use crate::feature::effects::rain::rain_uniform::RainUniform;
    use crate::feature::effects::rain::rings::rain_rings_reduce_parameters::RainRingsReduceParameters;
    use crate::feature::effects::translucency::glass::glass_copy_dispatch_parameters::GlassCopyDispatchParameters;
    use crate::feature::effects::translucency::glass::glass_copy_parameters::GlassCopyParameters;
    use crate::feature::effects::translucency::glass::glass_parameters::GlassParameters;
    use crate::feature::effects::translucency::glass::glass_uniform::GlassUniform;
    use crate::feature::effects::translucency::translucency_parameters::TranslucencyParameters;

    modules
      .declare::<GlassUniform>()
      .declare::<DistortUniform>()
      .declare::<FlareUniform>()
      .declare::<RainUniform>()
      .declare::<LightningStrikeUniform>();
    modules
      .add::<ParticleParameters<'_>>("generated/frame/particles")?
      .add::<DisplayBlendParameters>("generated/frame/display_blend")?
      .add::<DistortParameters<'_>>("generated/frame/distort")?
      .add::<TranslucencyParameters<'_>>("generated/static/translucency")?
      .add::<GlassParameters<'_>>("generated/static/glass")?
      .add::<GlassCopyDispatchParameters>("generated/frame/glass_copy_dispatch")?
      .add::<GlassCopyParameters>("generated/frame/glass_copy")?
      .add::<FlareDrawParameters<'_>>("generated/frame/flare")?
      .add::<FlareTextureParameters>("generated/frame/flare")?
      .add::<FlareMeasureParameters<'_>>("generated/frame/flare_visibility")?
      .add::<RainParameters<'_>>("generated/frame/rain")?
      .add::<RainLookParameters<'_>>("generated/frame/rain")?
      .add::<RainBlurParameters<'_>>("generated/frame/rain_blur")?
      .add::<RainRingsReduceParameters>("generated/frame/rain_rings")?
      .add::<LightningParameters<'_>>("generated/frame/lightning")?;

    Ok(())
  }
}
