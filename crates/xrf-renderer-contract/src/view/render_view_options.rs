use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::feature::image::display::render_tonemap_mode::RenderTonemapMode;
use crate::feature::image::resolve::render_antialiasing::RenderAntialiasing;
use crate::feature::lighting::model::render_color_space::RenderColorSpace;
use crate::feature::lighting::model::render_light_falloff::RenderLightFalloff;
use crate::feature::lighting::model::render_light_level::RenderLightLevel;
use crate::overlay::render_helper_options::RenderHelperOptions;
use crate::view::asset::render_asset_preview::RenderAssetPreview;
use crate::view::output::render_debug_view::RenderDebugView;
use crate::view::output::render_view_output::RenderViewOutput;
use crate::view::render_show_flags::RenderShowFlags;
use crate::view::render_view_features::RenderViewFeatures;
use crate::view::render_view_mode::RenderViewMode;

/// Options one viewport draws its scene with; the playback of the world itself is the world's own.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderViewOptions {
  pub show: RenderShowFlags,
  pub mode: RenderViewMode,
  pub features: RenderViewFeatures,
  pub output: RenderViewOutput,
  pub asset: RenderAssetPreview,
  pub helpers: RenderHelperOptions,
}

impl RenderViewOptions {
  /// Clamps the features, the output and a live object's look to their schema bounds; every other option is left alone.
  ///
  /// The renderer clamps on receipt, and a host clamps its own copy to show the value in use.
  pub fn hold_to_bounds(&mut self) {
    self.features.hold_to_bounds();
    self.output.hold_to_bounds();

    if let Some(object) = &mut self.asset.object {
      object.hold_to_bounds();
    }
  }

  /// Returns whether the scene holds exposed linear light that the window pass tonemaps.
  ///
  /// This needs a lit, solid view with the `Output` tonemap or linear lighting.
  pub fn is_scene_linear(&self) -> bool {
    (self.features.tonemap == RenderTonemapMode::Output || self.features.color_space == RenderColorSpace::Linear)
      && self.mode.is_lit
      && !self.mode.is_wireframe
  }

  /// Returns whether the view lights in linear light, which needs linear lighting and a lit, solid view.
  pub fn is_light_linear(&self) -> bool {
    self.features.color_space == RenderColorSpace::Linear && self.mode.is_lit && !self.mode.is_wireframe
  }

  /// Returns whether the view draws particles, which needs them shown and a lit view.
  pub fn is_particle_drawn(&self) -> bool {
    self.show.is_particled && self.mode.is_lit
  }

  /// Returns whether the lights' specular scales with their light as their diffuse does (`get_light_specular`).
  ///
  /// This holds at the anchored and physical levels. Otherwise the engine's specular weight over the authored colour is
  /// used.
  pub fn is_specular_linear(&self) -> bool {
    matches!(
      self.get_physical_light_level(),
      Some(RenderLightLevel::Anchored | RenderLightLevel::Physical)
    )
  }

  /// Returns whether lamps fall off by the windowed inverse square (`light_share` in `common/local_lights`), whose
  /// intensity follows the square of a light's range.
  ///
  /// It holds at the physical level always, at the anchored level as `RenderLightFalloff` asks, and never at the
  /// authored level.
  pub fn is_falloff_inverse_square(&self) -> bool {
    match self.get_physical_light_level() {
      Some(RenderLightLevel::Physical) => true,
      Some(RenderLightLevel::Anchored) => self.features.lights.falloff == RenderLightFalloff::Physical,
      Some(RenderLightLevel::Authored) | None => false,
    }
  }

  /// Returns the light level of a view in linear light (`is_light_linear`), or `None` for the engine's lighting.
  pub fn get_physical_light_level(&self) -> Option<RenderLightLevel> {
    self.is_light_linear().then_some(self.features.light_level)
  }

  /// Returns whether the view inspects its surfaces: wireframe, the asset checker, hidden alpha, or a debug view of
  /// parallax, normal maps, height maps or the sampled mip.
  pub fn is_inspecting_surfaces(&self) -> bool {
    self.mode.is_wireframe
      || self.asset.checker > 0.0
      || !self.show.is_alpha_visible
      || matches!(
        self.mode.debug_view,
        RenderDebugView::Parallax
          | RenderDebugView::NormalMaps
          | RenderDebugView::HeightMaps
          | RenderDebugView::SampledMip
      )
  }

  /// Returns whether the view traces rays through its scene, for reflections or for light occlusion.
  pub fn is_scene_traced(&self) -> bool {
    (self.features.reflections.is_traced && self.features.reflections.is_drawn()) || self.is_light_traced()
  }

  /// Returns whether the view traces what blocks its light: with traced ambient occlusion, or with DLSS ray
  /// reconstruction over linear light, which traces the shadows of the sun and the lamps.
  pub fn is_light_traced(&self) -> bool {
    let features: &RenderViewFeatures = &self.features;
    let is_reconstruction_asked: bool = features.antialiasing == RenderAntialiasing::Dlss
      && self.output.upscaling.is_ray_reconstructed
      && self.is_scene_linear();

    (features.ambient_occlusion.is_enabled && features.ambient_occlusion.is_traced()) || is_reconstruction_asked
  }
}
