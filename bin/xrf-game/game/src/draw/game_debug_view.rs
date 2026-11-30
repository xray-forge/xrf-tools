use xrf_renderer::RenderDebugView;

/// Which picture the game's view shows: its normal one, or one of the renderer's debug views of the targets the frame
/// is built from, the level's AI map among them. One at a time, chosen by the console's `debug_view` and the tools
/// bar's View menu, the normal picture at start, held by presentation and never saved, so a debug view forgotten on
/// never reaches the next run. FSR's own targets are left out: the game resolves its frame by its upscaling setting,
/// and they show nothing readable without FSR.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum GameDebugView {
  /// The finished frame.
  #[default]
  Final,
  /// How many neighbours each AI map node lacks.
  AiLinks,
  /// Each AI map node's cover from standing height.
  AiHighCover,
  /// Each AI map node's cover from crouching height.
  AiLowCover,
  /// The surfaces' own colour.
  Albedo,
  /// The surfaces' colour against the plausible albedo range.
  AlbedoRange,
  /// The surfaces' gloss.
  Gloss,
  /// The surfaces' view space normals.
  Normals,
  /// The surfaces' bump normals.
  Bumps,
  /// How far parallax shifts each texture.
  Parallax,
  /// The heights parallax reads.
  Heights,
  /// The mip each base texture is read at.
  SampledMip,
  /// The lighting model each surface is shaded with.
  Material,
  /// The distance from the camera.
  Depth,
  /// The baked hemisphere occlusion.
  Hemi,
  /// The baked sun occlusion.
  Sun,
  /// The sun the grass's detail slots store.
  DetailSun,
  /// The sky the grass's detail slots store.
  DetailHemi,
  /// The lamps' light the grass's detail slots store.
  DetailLight,
  /// The light the sun and the lamps accumulate.
  Light,
  /// The specular the sun and the lamps accumulate.
  Specular,
  /// The sun's shadow cascades.
  Cascades,
  /// How many lamps each pixel's cluster lists.
  LampsPerCluster,
  /// The screen-space ambient occlusion.
  AmbientOcclusion,
  /// The gathered bounced light.
  IndirectLight,
  /// The screen-space reflections as traced.
  Reflections,
  /// How each reflection ray ended.
  ReflectionEnds,
  /// The brightness in stops about middle grey.
  Luminance,
  /// How many surfaces were drawn over each pixel.
  Overdraw,
  /// How far each surface moved on the screen since the last frame.
  Motion,
}

impl GameDebugView {
  /// Every picture, in the order the console lists them and the View menu shows those it offers: the normal picture,
  /// the AI map's, then the surfaces', the light's and the frame's. The one list both are built from, so a view added
  /// here is listed, and offered where `is_offered` says, with no other change.
  pub(crate) const ALL: [Self; 30] = [
    Self::Final,
    Self::AiLinks,
    Self::AiHighCover,
    Self::AiLowCover,
    Self::Albedo,
    Self::AlbedoRange,
    Self::Gloss,
    Self::Normals,
    Self::Bumps,
    Self::Parallax,
    Self::Heights,
    Self::SampledMip,
    Self::Material,
    Self::Depth,
    Self::Hemi,
    Self::Sun,
    Self::DetailSun,
    Self::DetailHemi,
    Self::DetailLight,
    Self::Light,
    Self::Specular,
    Self::Cascades,
    Self::LampsPerCluster,
    Self::AmbientOcclusion,
    Self::IndirectLight,
    Self::Reflections,
    Self::ReflectionEnds,
    Self::Luminance,
    Self::Overdraw,
    Self::Motion,
  ];

  /// Its name, as `debug_view` takes it and the status read writes it; `off` for the normal picture.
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
      Self::Bumps => "bumps",
      Self::Parallax => "parallax",
      Self::Heights => "heights",
      Self::SampledMip => "sampled_mip",
      Self::Material => "material",
      Self::Depth => "depth",
      Self::Hemi => "hemi",
      Self::Sun => "sun",
      Self::DetailSun => "detail_sun",
      Self::DetailHemi => "detail_hemi",
      Self::DetailLight => "detail_light",
      Self::Light => "light",
      Self::Specular => "specular",
      Self::Cascades => "cascades",
      Self::LampsPerCluster => "lamps_per_cluster",
      Self::AmbientOcclusion => "ambient_occlusion",
      Self::IndirectLight => "indirect_light",
      Self::Reflections => "reflections",
      Self::ReflectionEnds => "reflection_ends",
      Self::Luminance => "luminance",
      Self::Overdraw => "overdraw",
      Self::Motion => "motion",
    }
  }

  /// Its title in the View menu and the frame readout.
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
      Self::Bumps => "Bumps",
      Self::Parallax => "Parallax",
      Self::Heights => "Heights",
      Self::SampledMip => "Sampled mip",
      Self::Material => "Material",
      Self::Depth => "Depth",
      Self::Hemi => "Baked hemisphere",
      Self::Sun => "Baked sun",
      Self::DetailSun => "Detail slot sun",
      Self::DetailHemi => "Detail slot hemisphere",
      Self::DetailLight => "Detail slot lamps",
      Self::Light => "Accumulated light",
      Self::Specular => "Accumulated specular",
      Self::Cascades => "Shadow cascades",
      Self::LampsPerCluster => "Lamps per cluster",
      Self::AmbientOcclusion => "Ambient occlusion",
      Self::IndirectLight => "Indirect light",
      Self::Reflections => "Reflections",
      Self::ReflectionEnds => "Reflection rays",
      Self::Luminance => "Luminance",
      Self::Overdraw => "Overdraw",
      Self::Motion => "Motion",
    }
  }

  /// What it shows and how its colours read, as `debug_view` lists it, after the renderer's own shaders.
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
      Self::Bumps => "each bumped surface's bump normal as colour, lavender where flat; red where a surface has none",
      Self::Parallax => "how far parallax shifts each texture, across in red and down in green; grey where none is",
      Self::Heights => "the heights parallax reads, from black low to white high; dim blue where a surface has none",
      Self::SampledMip => "the mip each texture is read at: green its full size, blue magnified, yellow to red smaller",
      Self::Material => "the lighting model each surface is shaded with, one grey a model",
      Self::Depth => "the distance from the camera, from dark near to light far",
      Self::Hemi => "how much of the sky each surface sees, as the level compiler baked it",
      Self::Sun => "how much of the sun each surface gets, as the level compiler baked it",
      Self::DetailSun => "the sun each 2 m grass slot stores, its sixteen steps as greys; dim elsewhere",
      Self::DetailHemi => "how much sky each 2 m grass slot stores, its sixteen steps as greys; dim elsewhere",
      Self::DetailLight => "the lamps' light each 2 m grass slot stores, as its colour; dim elsewhere",
      Self::Light => "the light the sun and the lamps add up to, before the surfaces' colour",
      Self::Specular => "the highlights the sun and the lamps add up to, apart from their diffuse light",
      Self::Cascades => "the sun's shadow cascade shading each pixel, a tint a cascade, darker where shadowed",
      Self::LampsPerCluster => "how many lamps each pixel's cluster lists: black none, blue one, to red at sixteen",
      Self::AmbientOcclusion => "how much ambient light the screen-space occlusion leaves; white where it is off",
      Self::IndirectLight => "the bounced light as it would light a white surface; black where none is gathered",
      Self::Reflections => "what each reflection ray met; deep blue where it met nothing, black where none is traced",
      Self::ReflectionEnds => "how each reflection ray ended, one colour a reason; black where none is traced",
      Self::Luminance => "the brightness in stops from middle grey: grey at it, blue below, green to red above",
      Self::Overdraw => "how many surfaces were drawn over each pixel, hidden or not: black none, blue one, red eight",
      Self::Motion => "how far each surface moved on the screen since the last frame: red across, green down",
    }
  }

  /// Whether the View menu offers it: the normal picture, the AI map's three, and those a level is debugged with
  /// first; the console's `debug_view` reaches every one.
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

  /// The renderer's debug view it shows.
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
      Self::Bumps => RenderDebugView::Bumps,
      Self::Parallax => RenderDebugView::Parallax,
      Self::Heights => RenderDebugView::Heights,
      Self::SampledMip => RenderDebugView::SampledMip,
      Self::Material => RenderDebugView::Material,
      Self::Depth => RenderDebugView::Depth,
      Self::Hemi => RenderDebugView::Hemi,
      Self::Sun => RenderDebugView::Sun,
      Self::DetailSun => RenderDebugView::DetailSun,
      Self::DetailHemi => RenderDebugView::DetailHemi,
      Self::DetailLight => RenderDebugView::DetailLight,
      Self::Light => RenderDebugView::Light,
      Self::Specular => RenderDebugView::Specular,
      Self::Cascades => RenderDebugView::Cascades,
      Self::LampsPerCluster => RenderDebugView::LampsPerCluster,
      Self::AmbientOcclusion => RenderDebugView::AmbientOcclusion,
      Self::IndirectLight => RenderDebugView::IndirectLight,
      Self::Reflections => RenderDebugView::Reflections,
      Self::ReflectionEnds => RenderDebugView::ReflectionEnds,
      Self::Luminance => RenderDebugView::Luminance,
      Self::Overdraw => RenderDebugView::Overdraw,
      Self::Motion => RenderDebugView::Motion,
    }
  }

  /// The view `name` names, case aside; none for a name no view has.
  pub(crate) fn of_name(name: &str) -> Option<Self> {
    Self::ALL
      .into_iter()
      .find(|view| view.get_name().eq_ignore_ascii_case(name))
  }
}
