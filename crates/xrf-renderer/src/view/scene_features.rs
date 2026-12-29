use crate::feature::effects::display_blend::display_blend_feature::DisplayBlendFeature;
use crate::feature::effects::particles::particles_view::ParticlesView;
use crate::feature::effects::rain::falling_rain_feature::FallingRainFeature;
use crate::feature::effects::rain::shadow::rain_shadow_map::RainShadowMap;
use crate::feature::effects::translucency::translucency_feature::TranslucencyFeature;
use crate::feature::image::bloom::bloom_feature::BloomFeature;
use crate::feature::image::exposure::exposure_feature::ExposureFeature;
use crate::feature::image::present::present_feature::PresentFeature;
use crate::feature::image::resolve::resolve_feature::ResolveFeature;
use crate::feature::lighting::lights::lights_feature::LightsFeature;
use crate::feature::lighting::shadows::level_shadows::LevelShadows;
use crate::feature::page::helpers_feature::HelpersFeature;
use crate::feature::page::overlays_feature::OverlaysFeature;
use crate::feature::page::pick_feature::PickFeature;
use crate::feature::scene::drawable::movable::movable_view::MovableView;
use crate::feature::scene::grass::grass_view::GrassView;
use crate::feature::scene::pyramid::nearest_depth_feature::NearestDepthFeature;
use crate::feature::scene::statics::cull::shadow_culls::ShadowCulls;
use crate::feature::scene::statics::statics_feature::StaticsFeature;
use crate::feature::scene::wind::wind_feature::WindFeature;
use crate::feature::tracing::reflection_probe::reflection_probe_cube::ReflectionProbeCube;
use crate::feature::tracing::reflections::reflection_feature::ReflectionFeature;
use crate::feature::tracing::view_tlas::view_tlas_feature::ViewTlasFeature;
use crate::feature::view::view_units::view_units;
use crate::feature::weather::sky::sky_feature::SkyFeature;
use crate::feature::weather::water::water_feature::WaterFeature;
use crate::feature::weather::wet::puddles::level_surface::LevelSurface;
use crate::feature::weather::wet::wet_feature::WetFeature;

/// View units shared between the parts of its frame, and the extra views it draws from: the sun's shadows, the top-down
/// maps and the reflection cube.
///
/// Units that draw in one part only are in `ViewStages`.
pub(crate) struct SceneFeatures {
  /// Static scene culls of every shadow and kept map this frame, run in one pass.
  pub shadow_culls: ShadowCulls,
  pub shadows: LevelShadows,
  /// Rain shadow map, while it rains or surfaces are wet.
  pub rain_shadow_map: Option<RainShadowMap>,
  /// Level's surface around the camera without its trees, while it is read (`is_level_surface_read`).
  pub level_surface: Option<LevelSurface>,
  /// Bind group layout for recreating the top-down maps' views.
  pub top_down_layout: wgpu::BindGroupLayout,
  /// Cube of the level around the camera, one face drawn per frame, read by reflections that hit nothing on the screen.
  pub reflection_probe: ReflectionProbeCube,
  /// Level's local lights, as used by this view.
  pub lights: LightsFeature,
  /// Page's overlays and the selection.
  pub overlays: OverlaysFeature,
  /// Level objects' helpers, drawn over the frame and picked.
  pub helpers: HelpersFeature,
  pub pick: PickFeature,
  pub wind: WindFeature,
  /// Level's grass, as planted and drawn by this view.
  pub grass: GrassView,
  /// Scene's movable objects, as cast into the sun cascades each frame.
  pub movable: MovableView,
  /// Scene's particles, as sorted and drawn by this view.
  pub particles: ParticlesView,
  pub bloom: BloomFeature,
  pub exposure: ExposureFeature,
  pub rain: FallingRainFeature,
  pub resolve: ResolveFeature,
  /// Nearest depth pyramid of all opaque kinds, marched by reflections and water.
  pub nearest_depth: NearestDepthFeature,
  pub reflections: ReflectionFeature,
  pub water: WaterFeature,
  pub translucency: TranslucencyFeature,
  /// Display values the translucent surfaces and the particles blend in.
  pub display_blend: DisplayBlendFeature,
  /// Scene's acceleration structure for this view's rays, traced by the lighting, the reflections and the water.
  pub view_tlas: ViewTlasFeature,
  pub wet: WetFeature,
  pub sky: SkyFeature,
  pub statics: StaticsFeature,
  pub present: PresentFeature,
}

impl SceneFeatures {
  /// Creates the units of a view that binds its views by `view_layout`.
  pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue, view_layout: &wgpu::BindGroupLayout) -> Self {
    Self {
      shadow_culls: ShadowCulls::new(device),
      shadows: LevelShadows::default(),
      rain_shadow_map: None,
      level_surface: None,
      top_down_layout: view_layout.clone(),
      reflection_probe: ReflectionProbeCube::new(device, view_layout),
      lights: LightsFeature::new(device),
      overlays: OverlaysFeature::default(),
      helpers: HelpersFeature::default(),
      wind: WindFeature::default(),
      grass: GrassView::new(device),
      movable: MovableView::default(),
      particles: ParticlesView::default(),
      bloom: BloomFeature::default(),
      exposure: ExposureFeature::new(device, queue),
      rain: FallingRainFeature::default(),
      resolve: ResolveFeature::default(),
      nearest_depth: NearestDepthFeature::default(),
      reflections: ReflectionFeature::default(),
      water: WaterFeature::default(),
      translucency: TranslucencyFeature::default(),
      display_blend: DisplayBlendFeature::default(),
      view_tlas: ViewTlasFeature::default(),
      wet: WetFeature::default(),
      sky: SkyFeature::default(),
      pick: PickFeature::default(),
      statics: StaticsFeature::new(device),
      present: PresentFeature::default(),
    }
  }

  /// Returns whether the level's surface is read, by the puddles placed on it or by the refractive drops whose rings
  /// ripple the scene's refractive water.
  pub(crate) fn is_level_surface_read(&self) -> bool {
    self.wet.is_puddled() || (self.wet.is_wet() && self.water.has_refractive() && self.rain.is_refractive())
  }

  /// Takes over the large GPU resources of `last`; a unit not listed starts without any.
  pub(crate) fn reuse_resources(&mut self, last: Self) {
    self.shadows.reuse_resources(last.shadows);
    self.reflection_probe.reuse_resources(last.reflection_probe);
    self.grass.reuse_resources(last.grass);
    self.resolve.reuse_resources(last.resolve);
    self.nearest_depth = last.nearest_depth;
    self.reflections.reuse_resources(last.reflections);
    self.water.reuse_resources(last.water);
    self.sky.reuse_resources(last.sky);
    self.statics.reuse_resources(last.statics);
  }
}

view_units!(SceneFeatures {
  lights,
  overlays,
  helpers,
  wind,
  grass,
  movable,
  particles,
  bloom,
  exposure,
  rain,
  resolve,
  nearest_depth,
  reflections,
  water,
  translucency,
  display_blend,
  view_tlas,
  wet,
  sky,
  pick,
  statics,
  present,
  shadows,
  rain_shadow_map,
  level_surface,
  reflection_probe,
  shadow_culls,
});
