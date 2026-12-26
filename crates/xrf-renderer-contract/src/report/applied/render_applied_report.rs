use serde::{Deserialize, Serialize};

use crate::feature::image::bloom::render_bloom_mode::RenderBloomMode;
use crate::feature::image::resolve::render_antialiasing::RenderAntialiasing;
use crate::feature::lighting::ambient_occlusion::render_ambient_occlusion_method::RenderAmbientOcclusionMethod;
use crate::feature::lighting::ambient_occlusion::render_ambient_occlusion_settings::RenderAmbientOcclusionSettings;
use crate::feature::lighting::lights::render_lights_settings::RenderLightsSettings;
use crate::report::applied::render_applied_grass::RenderAppliedGrass;
use crate::report::applied::render_applied_height_fog::RenderAppliedHeightFog;
use crate::report::applied::render_applied_indirect_light::RenderAppliedIndirectLight;
use crate::report::applied::render_applied_lighting::RenderAppliedLighting;
use crate::report::applied::render_applied_reflections::RenderAppliedReflections;
use crate::report::applied::render_applied_shadows::RenderAppliedShadows;
use crate::view::output::render_scale::RenderScale;

/// Settings a viewport's frames are drawn with, after the renderer resolved the requested ones; sent on every change.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderAppliedReport {
  /// Antialiasing of the finished frame, `None` while a debug target is shown.
  pub antialiasing: RenderAntialiasing,
  /// Whether DLSS ray reconstruction is in use.
  pub is_ray_reconstructed: bool,
  /// Drawing size of the scene relative to the viewport; always native without a level.
  pub render_scale: RenderScale,
  /// Shadow of the sun, or `None` when no cascade is drawn.
  pub shadows: Option<RenderAppliedShadows>,
  /// Ambient occlusion, or `None` when it is off or the scene is unlit.
  pub ambient_occlusion: Option<RenderAmbientOcclusionSettings>,
  /// Method of the ambient occlusion, or `None` when it is not drawn; VBAO when RTAO is requested on a GPU without ray
  /// tracing.
  pub ambient_occlusion_method: Option<RenderAmbientOcclusionMethod>,
  /// Screen-space indirect light, or `None` when it is not gathered.
  pub indirect_light: Option<RenderAppliedIndirectLight>,
  /// Screen-space reflections, or `None` when they are not traced.
  pub reflections: Option<RenderAppliedReflections>,
  /// Height fog, or `None` when it is not drawn.
  pub height_fog: Option<RenderAppliedHeightFog>,
  /// Whether the sky is debanded.
  pub is_sky_debanded: bool,
  /// Bloom method, or `None` when no bloom is drawn.
  pub bloom: Option<RenderBloomMode>,
  /// Local lights, or `None` when they are off.
  pub lights: Option<RenderLightsSettings>,
  /// Grass, or `None` when none is planted.
  pub grass: Option<RenderAppliedGrass>,
  /// Whether water is drawn.
  pub is_water: bool,
  /// Current light of the weather, or `None` for an asset viewer's own light.
  pub lighting: Option<RenderAppliedLighting>,
  /// `suns.ltx` section of the sun or moon sprite in the sky, or `None` when the sky shows neither.
  pub sun: Option<String>,
}
