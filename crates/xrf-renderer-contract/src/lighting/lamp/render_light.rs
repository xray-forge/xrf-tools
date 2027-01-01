use xrf_math::glam::Vec3;

use crate::lighting::lamp::render_light_spot::RenderLightSpot;
use crate::lighting::lamp::render_light_volumetrics::RenderLightVolumetrics;

/// Local light, a point light or a spot, as it is placed in a scene, in renderer space.
///
/// A frame may draw it otherwise (`RenderLightState`). Its shadow maps are sized by what it is placed with, so a light
/// that flickers keeps them.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderLight {
  pub position: Vec3,
  /// Colour times the intensity.
  pub color: Vec3,
  /// Distance the light reaches, in metres.
  pub range: f32,
  /// Largest range any frame gives the light, by which it is culled and its shadows are drawn.
  pub max_range: f32,
  /// Radius of the emitter, in metres, which its penumbras widen with and inside which its falloff stops growing.
  pub source_radius: f32,
  /// Cone of a spot; `None` for a point light.
  pub spot: Option<RenderLightSpot>,
  /// Distance from the light at which its shadows start, in metres; zero for the default.
  pub shadow_near_plane: f32,
  /// Whether the light casts shadows; only a light that does scatters shafts and fades out with distance.
  pub is_shadowed: bool,
  /// Whether lightmaps already hold the light, so it is drawn only when `RenderLightsSettings::is_level_lights` asks.
  pub is_baked: bool,
  pub volumetrics: RenderLightVolumetrics,
}
