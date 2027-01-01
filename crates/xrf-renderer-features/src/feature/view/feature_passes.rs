use xrf_error::XrfResult;
use xrf_renderer_core::PassParameters;

use crate::feature::effects::effect_passes::EffectPasses;
use crate::feature::image::image_passes::ImagePasses;
use crate::feature::image::present::present_pass::PresentPass;
use crate::feature::lighting::lighting_passes::LightingPasses;
use crate::feature::page::backdrop::backdrop_pass::BackdropPass;
use crate::feature::page::overlay::overlay_pass::OverlayPass;
use crate::feature::scene::scene_passes::ScenePasses;
use crate::feature::scene::statics::draw::static_draw_parameters::StaticDrawParameters;
use crate::feature::tracing::tracing_passes::TracingPasses;
use crate::feature::view::fallback_textures::FallbackTextures;
use crate::feature::view::level_passes::LevelPasses;
use crate::feature::weather::sky::sky_bindings::SkyBindings;
use crate::feature::weather::weather_passes::WeatherPasses;
use crate::pass::build::pass_build::PassBuild;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::view::view_binding::ViewBinding;

/// Passes of every feature, built once and shared by all views, with the layout and the textures they bind.
pub struct FeaturePasses {
  pub view_layout: wgpu::BindGroupLayout,
  /// Sky textures bound by the lit and traced passes.
  sky: SkyBindings,
  /// Empty textures bound in place of those the frame does not draw.
  fallback_textures: FallbackTextures,
  pub scene: ScenePasses,
  lighting: LightingPasses,
  tracing: TracingPasses,
  weather: WeatherPasses,
  effects: EffectPasses,
  pub image: ImagePasses,
  /// Pass that places each viewport's picture into its window rectangle.
  pub present: PresentPass,
  /// Page backdrop drawn under every window's viewports.
  pub backdrop: BackdropPass,
  pub overlay: OverlayPass,
}

impl FeaturePasses {
  /// Builds every pass from `source`, the groups of a level's frame in parallel. `textures` is the layout of the level's
  /// textures.
  ///
  /// # Errors
  ///
  /// Returns an error when a pass's shaders fail to compose or compile.
  pub fn new(source: PipelineSource<'_>, queue: &wgpu::Queue, textures: &wgpu::BindGroupLayout) -> XrfResult<Self> {
    let device: &wgpu::Device = source.device;
    let view_layout: wgpu::BindGroupLayout = ViewBinding::create_layout(device);
    let sky: SkyBindings = SkyBindings::new(device);
    let fallback_textures: FallbackTextures = FallbackTextures::new(device);
    // Bind group layout of the clusters in every static draw, created from the draws' own parameters.
    let scene_layout: wgpu::BindGroupLayout = StaticDrawParameters::create_layout(device);
    // Cloned, as the passes take the originals once every one is built.
    let (view, sky_layout, nothing) = (
      view_layout.clone(),
      sky.get_layout().clone(),
      fallback_textures.color.clone(),
    );
    let build: PassBuild<'_> = PassBuild {
      source,
      queue,
      view: &view,
      scene: &scene_layout,
      texture: textures,
      sky: &sky_layout,
      nothing: &nothing,
    };

    let passes: Self = std::thread::scope(|threads| -> XrfResult<Self> {
      let scene = threads.spawn(move || ScenePasses::new(build));
      let lighting = threads.spawn(move || LightingPasses::new(build));
      let tracing = threads.spawn(move || TracingPasses::new(build));
      let weather = threads.spawn(move || WeatherPasses::new(build));
      let effects = threads.spawn(move || EffectPasses::new(build));
      let image = threads.spawn(move || ImagePasses::new(build));

      Ok(Self {
        scene: PassBuild::join(scene)?,
        lighting: PassBuild::join(lighting)?,
        tracing: PassBuild::join(tracing)?,
        weather: PassBuild::join(weather)?,
        effects: PassBuild::join(effects)?,
        image: PassBuild::join(image)?,
        present: PresentPass::new(source, &view),
        backdrop: BackdropPass::new(source),
        overlay: OverlayPass::new(queue, source, &view),
        sky,
        fallback_textures,
        view_layout,
      })
    })?;

    source.warm(&passes.image.mip_chain_bloom.describe_pipelines())?;

    Ok(passes)
  }

  /// Returns the passes of a level's frame, whose units create pipelines from `pipelines`.
  pub fn get_level_passes<'a>(&'a self, pipelines: PipelineSource<'a>) -> LevelPasses<'a> {
    LevelPasses {
      pipelines,
      sky: &self.sky,
      fallback_textures: &self.fallback_textures,
      scene: &self.scene,
      lighting: &self.lighting,
      tracing: &self.tracing,
      weather: &self.weather,
      effects: &self.effects,
      image: &self.image,
    }
  }

  /// Rebuilds the passes from a reloaded library; a pass whose edit is broken keeps its last good pipelines.
  pub fn refresh(&mut self, source: PipelineSource<'_>) {
    self.scene.refresh(source);
    self.lighting.refresh(source);
    self.tracing.refresh(source);
    self.weather.refresh(source);
    self.effects.refresh(source);
    self.image.refresh(source);
    self.present.refresh(source);
    self.backdrop.refresh(source);
    self.overlay.refresh(source);
  }
}
