use serde::{Deserialize, Serialize};
use xrf_renderer_contract::RenderDebugView;

/// Picture the view shows: the normal one or a renderer debug view, normal at start and never saved.
///
/// `view debug` and the View menu choose it, by the serde name that [`Self::get_name`] returns. FSR's own targets are
/// left out, because they are unreadable without FSR.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum GameDebugView {
  /// Finished frame.
  #[default]
  #[serde(rename = "off")]
  Final,
  /// Number of neighbours each AI map node lacks.
  AiLinks,
  /// Cover of each AI map node from standing height.
  AiHighCover,
  /// Cover of each AI map node from crouching height.
  AiLowCover,
  /// Surface colour.
  Albedo,
  /// Surface colour against the plausible albedo range.
  AlbedoRange,
  /// Surface gloss.
  Gloss,
  /// Surface normals in view space.
  Normals,
  /// Bump normals.
  NormalMaps,
  /// Parallax shift of each texture.
  Parallax,
  /// Height maps that parallax reads.
  HeightMaps,
  /// Mip level each base texture is read at.
  SampledMip,
  /// Lighting model of each surface.
  Material,
  /// Kind of surface by the G-buffer's flags.
  #[serde(rename = "gbuffer_flags")]
  GBufferFlags,
  /// Distance from the camera.
  Depth,
  /// Baked hemisphere occlusion.
  Hemi,
  /// Baked sun occlusion.
  Sun,
  /// Sun light stored in the grass's detail slots.
  DetailSun,
  /// Sky light stored in the grass's detail slots.
  DetailHemi,
  /// Local light stored in the grass's detail slots.
  DetailLight,
  /// Diffuse light accumulated from the sun and the lights.
  Light,
  /// Specular light accumulated from the sun and the lights.
  Specular,
  /// Shadow cascades of the sun.
  Cascades,
  /// Number of lights in each pixel's cluster.
  LightsPerCluster,
  /// Screen-space ambient occlusion.
  AmbientOcclusion,
  /// Gathered bounced light.
  IndirectLight,
  /// Screen-space reflections as traced.
  Reflections,
  /// Result of each reflection ray.
  ReflectionEnds,
  /// Brightness in stops from middle grey.
  Luminance,
  /// Number of surfaces drawn over each pixel.
  Overdraw,
  /// Number of times the G-buffer shades each 2 by 2 quad of pixels.
  QuadOverdraw,
  /// Motion of each surface on the screen since the last frame.
  MotionVectors,
}

impl GameDebugView {
  /// Every view in console order: normal, AI map, surfaces, light, frame.
  ///
  /// The View menu filters the list by [`Self::is_offered`].
  pub(crate) const ALL: [Self; 32] = [
    Self::Final,
    Self::AiLinks,
    Self::AiHighCover,
    Self::AiLowCover,
    Self::Albedo,
    Self::AlbedoRange,
    Self::Gloss,
    Self::Normals,
    Self::NormalMaps,
    Self::Parallax,
    Self::HeightMaps,
    Self::SampledMip,
    Self::Material,
    Self::GBufferFlags,
    Self::Depth,
    Self::Hemi,
    Self::Sun,
    Self::DetailSun,
    Self::DetailHemi,
    Self::DetailLight,
    Self::Light,
    Self::Specular,
    Self::Cascades,
    Self::LightsPerCluster,
    Self::AmbientOcclusion,
    Self::IndirectLight,
    Self::Reflections,
    Self::ReflectionEnds,
    Self::Luminance,
    Self::Overdraw,
    Self::QuadOverdraw,
    Self::MotionVectors,
  ];

  /// Returns the name in `view debug` and the status read; `off` for the normal picture.
  pub(crate) fn get_name(self) -> &'static str {
    match self {
      Self::Final => "off",
      Self::AiLinks => "ai_links",
      Self::AiHighCover => "ai_high_cover",
      Self::AiLowCover => "ai_low_cover",
      Self::Albedo => "albedo",
      Self::AlbedoRange => "albedo_range",
      Self::Gloss => "gloss",
      Self::Normals => "normals",
      Self::NormalMaps => "normal_maps",
      Self::Parallax => "parallax",
      Self::HeightMaps => "height_maps",
      Self::SampledMip => "sampled_mip",
      Self::Material => "material",
      Self::GBufferFlags => "gbuffer_flags",
      Self::Depth => "depth",
      Self::Hemi => "hemi",
      Self::Sun => "sun",
      Self::DetailSun => "detail_sun",
      Self::DetailHemi => "detail_hemi",
      Self::DetailLight => "detail_light",
      Self::Light => "light",
      Self::Specular => "specular",
      Self::Cascades => "cascades",
      Self::LightsPerCluster => "lights_per_cluster",
      Self::AmbientOcclusion => "ambient_occlusion",
      Self::IndirectLight => "indirect_light",
      Self::Reflections => "reflections",
      Self::ReflectionEnds => "reflection_ends",
      Self::Luminance => "luminance",
      Self::Overdraw => "overdraw",
      Self::QuadOverdraw => "quad_overdraw",
      Self::MotionVectors => "motion_vectors",
    }
  }

  /// Returns the title for the View menu and the frame readout.
  pub(crate) fn get_title(self) -> &'static str {
    match self {
      Self::Final => "Normal picture",
      Self::AiLinks => "AI map: missing links",
      Self::AiHighCover => "AI map: high cover",
      Self::AiLowCover => "AI map: low cover",
      Self::Albedo => "Albedo",
      Self::AlbedoRange => "Albedo range",
      Self::Gloss => "Gloss",
      Self::Normals => "Normals",
      Self::NormalMaps => "Normal maps",
      Self::Parallax => "Parallax",
      Self::HeightMaps => "Height maps",
      Self::SampledMip => "Sampled mip",
      Self::Material => "Material",
      Self::GBufferFlags => "G-buffer flags",
      Self::Depth => "Depth",
      Self::Hemi => "Baked hemisphere",
      Self::Sun => "Baked sun",
      Self::DetailSun => "Detail slot sun",
      Self::DetailHemi => "Detail slot hemisphere",
      Self::DetailLight => "Detail slot lights",
      Self::Light => "Accumulated light",
      Self::Specular => "Accumulated specular",
      Self::Cascades => "Shadow cascades",
      Self::LightsPerCluster => "Lights per cluster",
      Self::AmbientOcclusion => "Ambient occlusion",
      Self::IndirectLight => "Indirect light",
      Self::Reflections => "Reflections",
      Self::ReflectionEnds => "Reflection rays",
      Self::Luminance => "Luminance",
      Self::Overdraw => "Overdraw",
      Self::QuadOverdraw => "Quad overdraw",
      Self::MotionVectors => "Motion vectors",
    }
  }

  /// Describes the picture and its colours for `view debug`.
  pub(crate) fn describe(self) -> &'static str {
    match self {
      Self::Final => "the finished frame, every pass applied",
      Self::AiLinks => {
        "each AI map node over its cell by how many of its four neighbours it lacks: green none, yellow one, orange \
         two, red three, dark red all four; cell edges darkened; dim albedo grey off the map or above a node"
      }
      Self::AiHighCover => {
        "each AI map node's cover from standing height, its four directions' mean in sixteen greys, black covered to \
         white open; cell edges darkened; dim albedo grey off the map or above a node"
      }
      Self::AiLowCover => {
        "each AI map node's cover from crouching height, as ai_high_cover shows it: black covered to white open"
      }
      Self::Albedo => "each surface's own colour, before any light",
      Self::AlbedoRange => "each surface's colour as linear albedo: grey within 3% to 90%, blue darker, red brighter",
      Self::Gloss => "how glossy each surface is, from black for matte to white",
      Self::Normals => "the way each surface faces, relative to the camera, as colour",
      Self::NormalMaps => {
        "each normal-mapped surface's normal as colour, lavender where flat; red without a normal map"
      }
      Self::Parallax => "how far parallax shifts each texture, across in red and down in green; grey where none is",
      Self::HeightMaps => "the height maps parallax reads, black low to white high; dim blue where a surface has none",
      Self::SampledMip => "the mip each texture is read at: green its full size, blue magnified, yellow to red smaller",
      Self::Material => "the lighting model each surface is shaded with, one grey a model",
      Self::GBufferFlags => {
        "the kind of surface the G-buffer's flags tell: grass light green, leaves deep green, both dimmer where not lit \
         as foliage, self-lit yellow, terrain brown, parallax-marched steep surfaces blue; others dim albedo grey"
      }
      Self::Depth => "the distance from the camera, from dark near to light far",
      Self::Hemi => "how much of the sky each surface sees, as the level compiler baked it",
      Self::Sun => "how much of the sun each surface gets, as the level compiler baked it",
      Self::DetailSun => "the sun each 2 m grass slot stores, its sixteen steps as greys; dim elsewhere",
      Self::DetailHemi => "how much sky each 2 m grass slot stores, its sixteen steps as greys; dim elsewhere",
      Self::DetailLight => "the local light each 2 m grass slot stores, as its colour; dim elsewhere",
      Self::Light => "the light the sun and the lights add up to, before the surfaces' colour",
      Self::Specular => "the highlights the sun and the lights add up to, apart from their diffuse light",
      Self::Cascades => "the sun's shadow cascade shading each pixel, a tint a cascade, darker where shadowed",
      Self::LightsPerCluster => "how many lights each pixel's cluster lists: black none, blue one, to red at sixteen",
      Self::AmbientOcclusion => "how much ambient light the screen-space occlusion leaves; white where it is off",
      Self::IndirectLight => "the bounced light as it would light a white surface; black where none is gathered",
      Self::Reflections => "what each reflection ray met; deep blue where it met nothing, black where none is traced",
      Self::ReflectionEnds => "how each reflection ray ended, one colour a reason; black where none is traced",
      Self::Luminance => "the brightness in stops from middle grey: grey at it, blue below, green to red above",
      Self::Overdraw => "how many surfaces were drawn over each pixel, hidden or not: black none, blue one, red eight",
      Self::QuadOverdraw => "how many times each 2x2 quad is shaded, once a triangle seen: blue once, red four times",
      Self::MotionVectors => "how far each surface moved on the screen since the last frame: red across, green down",
    }
  }

  /// Returns whether the View menu offers the view: normal, the three AI map views and the most used ones.
  pub(crate) fn is_offered(self) -> bool {
    matches!(
      self,
      Self::Final
        | Self::AiLinks
        | Self::AiHighCover
        | Self::AiLowCover
        | Self::Albedo
        | Self::Normals
        | Self::Light
        | Self::Cascades
        | Self::Overdraw
    )
  }

  /// Returns the renderer debug view.
  pub(crate) fn get_render(self) -> RenderDebugView {
    match self {
      Self::Final => RenderDebugView::Final,
      Self::AiLinks => RenderDebugView::AiLinks,
      Self::AiHighCover => RenderDebugView::AiHighCover,
      Self::AiLowCover => RenderDebugView::AiLowCover,
      Self::Albedo => RenderDebugView::Albedo,
      Self::AlbedoRange => RenderDebugView::AlbedoRange,
      Self::Gloss => RenderDebugView::Gloss,
      Self::Normals => RenderDebugView::Normal,
      Self::NormalMaps => RenderDebugView::NormalMaps,
      Self::Parallax => RenderDebugView::Parallax,
      Self::HeightMaps => RenderDebugView::HeightMaps,
      Self::SampledMip => RenderDebugView::SampledMip,
      Self::Material => RenderDebugView::Material,
      Self::GBufferFlags => RenderDebugView::GBufferFlags,
      Self::Depth => RenderDebugView::Depth,
      Self::Hemi => RenderDebugView::Hemi,
      Self::Sun => RenderDebugView::Sun,
      Self::DetailSun => RenderDebugView::DetailSun,
      Self::DetailHemi => RenderDebugView::DetailHemi,
      Self::DetailLight => RenderDebugView::DetailLight,
      Self::Light => RenderDebugView::Light,
      Self::Specular => RenderDebugView::Specular,
      Self::Cascades => RenderDebugView::Cascades,
      Self::LightsPerCluster => RenderDebugView::LightsPerCluster,
      Self::AmbientOcclusion => RenderDebugView::AmbientOcclusion,
      Self::IndirectLight => RenderDebugView::IndirectLight,
      Self::Reflections => RenderDebugView::Reflections,
      Self::ReflectionEnds => RenderDebugView::ReflectionEnds,
      Self::Luminance => RenderDebugView::Luminance,
      Self::Overdraw => RenderDebugView::Overdraw,
      Self::QuadOverdraw => RenderDebugView::QuadOverdraw,
      Self::MotionVectors => RenderDebugView::MotionVectors,
    }
  }
}
