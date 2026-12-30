use crate::feature::effects::effect_passes::EffectPasses;
use crate::feature::image::image_passes::ImagePasses;
use crate::feature::lighting::lighting_passes::LightingPasses;
use crate::feature::scene::scene_passes::ScenePasses;
use crate::feature::tracing::tracing_passes::TracingPasses;
use crate::feature::view::fallback_textures::FallbackTextures;
use crate::feature::weather::sky::sky_bindings::SkyBindings;
use crate::feature::weather::weather_passes::WeatherPasses;
use crate::pass::build::pipeline_source::PipelineSource;

/// Passes of a level's frame, borrowed together from the GPU state and grouped by the part of the frame they draw.
#[derive(Clone, Copy)]
pub(crate) struct LevelPasses<'a> {
  /// Pipeline source of the feature units.
  pub pipelines: PipelineSource<'a>,
  /// Sky textures bound by the lit and traced passes.
  pub sky: &'a SkyBindings,
  /// Textures bound in place of those the frame does not draw.
  pub fallback_textures: &'a FallbackTextures,
  pub scene: &'a ScenePasses,
  pub lighting: &'a LightingPasses,
  pub tracing: &'a TracingPasses,
  pub weather: &'a WeatherPasses,
  pub effects: &'a EffectPasses,
  pub image: &'a ImagePasses,
}
