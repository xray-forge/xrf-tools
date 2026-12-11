use serde::{Deserialize, Serialize};

/// Which picture a viewport shows: its finished frame, or one of the targets the frame was built from.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RenderDebugView {
  /// The finished frame.
  #[default]
  Final,
  /// The G-buffer's albedo, raw.
  Albedo,
  /// The gloss the albedo target carries in its alpha.
  Gloss,
  /// The view space normal, remapped to colour.
  Normal,
  /// The baked hemisphere occlusion.
  Hemi,
  /// The baked sun occlusion.
  Sun,
  /// The lighting model slice the G-buffer keeps (`material_slice`).
  Material,
  /// View distance, logarithmic: near dark, far light.
  Depth,
  /// What the sun and the lights accumulated.
  Light,
  /// The screen's occlusion, white where it is off.
  AmbientOcclusion,
  /// How far each surface moved on the screen since the last frame: red across, green down, grey still.
  MotionVectors,
  /// The indirect light as it would light a white surface, black where it is not gathered.
  IndirectLight,
  /// The screen-space reflections as traced: what a ray met in its colour, deep blue where it met nothing and the cube
  /// stands, black where nothing is traced.
  Reflections,
  /// How each reflection ray ended, one colour a reason (`common/reflection_end.wgsl`); black where nothing is traced.
  ReflectionEnds,
  /// How far parallax moved each surface's texture: across in red and down in green about a half, out to the march's
  /// reach, over full blue; a half in both where a surface takes parallax but stands past its reach; every other
  /// surface a dim grey of its own brightness.
  Parallax,
  /// Which surfaces are normal mapped: a normal-mapped one's normal in its own tangent space as a normal map colours
  /// it, lavender where flat, a terrain's by its four details' normal maps; a surface without one red by its
  /// brightness.
  NormalMaps,
  /// The height maps parallax reads: a terrain's details' weighed by its mask, an installation's own or derived from
  /// their normal maps, and a steep surface's, grey from black low to white high; every other surface a dim blue.
  HeightMaps,
  /// The scene's luminance in stops about middle grey, one colour a stop: blues below, grey at middle grey, green to
  /// red above, white six stops over and black six under.
  Luminance,
  /// The albedo's luminance read as linear light: grey within the plausible 0.03 to 0.9, blue below, red above.
  AlbedoRange,
  /// How many of the static scene's surfaces were drawn over each pixel, hidden or not: black none, then blue through
  /// green and yellow to red at eight.
  Overdraw,
  /// How many times the G-buffer shades each 2 by 2 quad of pixels the static scene or the grass shows, once a triangle
  /// seen in it: blue once, green twice, yellow three times, red four, black where neither is drawn. A quad of four
  /// lanes shades a triangle's pixels and its helpers beside them, so the more triangles a quad sees, the more lanes
  /// shade nothing kept. Black where the device cannot name a pixel's triangle.
  QuadOverdraw,
  /// Which of the sun's cascades shades each pixel, a tint a cascade from the nearest, darker where it shadows, grey
  /// past them all; striped within the reach the grass's cards cast their shadows to.
  Cascades,
  /// How many lights the cluster each pixel falls in lists: black none, then blue through green and yellow to red at
  /// sixteen.
  LightsPerCluster,
  /// The mip a surface's base texture is read at: green its own size, blue where it is magnified, yellow to red as
  /// smaller mips are read; grey where a surface has no base texture.
  SampledMip,
  /// The specular the sun and the lights accumulated, kept apart from their diffuse in the light target's alpha.
  Specular,
  /// The detail slots' stored sun (`c_dir`) over their ground and tufts, sixteen greys from black to white with slot
  /// edges darkened; dim albedo grey over empty slots, above their heights or elsewhere.
  DetailSun,
  /// The detail slots' stored hemisphere (`c_hemi`), shown as `DetailSun`.
  DetailHemi,
  /// The detail slots' stored lamp light (`c_r`, `c_g`, `c_b`) as one colour, shown as `DetailSun`.
  DetailLight,
  /// Each AI map node's standing cover over its cell: the mean of its four directions in sixteen greys, black covered
  /// to white open, cell edges darkened; dim albedo grey off the map or above a node.
  AiHighCover,
  /// Each AI map node's crouching cover, shown as `AiHighCover`.
  AiLowCover,
  /// How many neighbours each AI map node lacks, shown as `AiHighCover`: green for none, then yellow, orange, red and
  /// dark red for one to four.
  AiLinks,
  /// The kind of surface the G-buffer's flags tell at each pixel, the first that holds: grass light green, leaves and
  /// the impostors standing for trees deep green, both dimmer where not lit as foliage, self-lit yellow, terrain brown,
  /// a steep surface parallax marched blue; every other surface a dim grey of its albedo, black where nothing is drawn.
  GBufferFlags,
  /// FSR's masks at each pixel's drawn texel: how reactive it is (moving apart from what it lands on, or a plant the
  /// wind moved) in red, how disoccluded in green, how far its shading changed in blue.
  FsrMasks,
  /// How far FSR trusts each pixel's history, from black for none to white; red where it starts afresh.
  FsrHistoryTrust,
  /// FSR's thin-feature locks: each pixel's lock in green, full where it holds the history against clamping; red
  /// where a new lock was found this frame.
  FsrLocks,
  /// How strongly FSR finds each pixel's luma flickering back to an earlier frame's, which lets its history hold.
  FsrLumaInstability,
  /// How much of each pixel FSR takes from this frame rather than its history, from black for none to white for all,
  /// as its square root so a frame's usual small share reads.
  FsrFrameShare,
}

impl RenderDebugView {
  /// The number the present shader tells it by.
  pub fn get_index(self) -> u32 {
    self as u32
  }

  /// Whether it shows FSR's own targets, which FSR resolves for whatever antialiasing the view asks for.
  pub fn is_fsr(self) -> bool {
    matches!(
      self,
      Self::FsrMasks | Self::FsrHistoryTrust | Self::FsrLocks | Self::FsrLumaInstability | Self::FsrFrameShare
    )
  }
}
