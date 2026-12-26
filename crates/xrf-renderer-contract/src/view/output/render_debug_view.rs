use serde::{Deserialize, Serialize};

/// Picture a viewport shows: the finished frame, or an intermediate target or measurement of it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RenderDebugView {
  /// The finished frame.
  #[default]
  Final,
  /// Albedo of the G-buffer, unlit.
  Albedo,
  /// Gloss, stored in the albedo target's alpha.
  Gloss,
  /// View-space normal, remapped to colour.
  Normal,
  /// Baked hemisphere occlusion.
  Hemi,
  /// Baked sun occlusion.
  Sun,
  /// Lighting model slice stored in the G-buffer (`material_slice`).
  Material,
  /// View distance on a logarithmic scale, dark near and light far.
  Depth,
  /// Accumulated light of the sun and the lamps.
  Light,
  /// Ambient occlusion, white where it is off.
  AmbientOcclusion,
  /// Screen motion of each surface since the last frame: red across, green down, grey when still.
  MotionVectors,
  /// Indirect light as it would light a white surface, black where it is not gathered.
  IndirectLight,
  /// Screen-space reflections as traced: the reflected colour, deep blue where a ray missed and the cube is used, black
  /// where nothing is traced.
  Reflections,
  /// Reason each reflection ray ended, one colour each (`common/reflection_end.wgsl`), black where nothing is traced.
  ReflectionEnds,
  /// Texture shift from parallax: across in red and down in green around 0.5, scaled to the march's reach, with full
  /// blue.
  ///
  /// Both are 0.5 on a parallax surface past its range. Other surfaces are a dim grey of their own brightness.
  Parallax,
  /// Normal-mapped surfaces, coloured by their tangent-space normal as a normal map is, so flat is lavender.
  ///
  /// Terrain uses the normal maps of its four details. Surfaces without one are red by their brightness.
  NormalMaps,
  /// Height maps read by parallax, from black for low to white for high; other surfaces are dim blue.
  ///
  /// Terrain shows its details' heights weighted by its mask, stored or derived from their normal maps.
  HeightMaps,
  /// Scene luminance in stops around middle grey, one colour a stop.
  ///
  /// Middle grey is grey, below it is blue and above it green to red, with white at six stops over and black at six
  /// under.
  Luminance,
  /// Albedo luminance in linear light: grey in the plausible range of 0.03 to 0.9, blue below, red above.
  AlbedoRange,
  /// Number of static surfaces drawn over each pixel, hidden ones included: black for none, then blue, green, yellow
  /// and red at eight.
  Overdraw,
  /// Times the G-buffer shades each 2 by 2 quad of pixels, once per triangle seen in it, for static surfaces and grass.
  ///
  /// Blue is once, green twice, yellow three times and red four. A quad shades helper pixels too, so more triangles
  /// waste more work. Black means nothing is drawn there, or the device cannot identify a pixel's triangle.
  QuadOverdraw,
  /// Sun cascade that shades each pixel: one tint a cascade, darker in shadow, grey past the last.
  ///
  /// Stripes mark the range in which grass cards cast shadows.
  Cascades,
  /// Number of lights in the cluster of each pixel: black for none, then blue, green, yellow and red at sixteen.
  LightsPerCluster,
  /// Mip at which each surface's base texture is read: green for full size, blue when magnified, yellow to red for
  /// smaller mips.
  ///
  /// Surfaces without a base texture are grey.
  SampledMip,
  /// Accumulated specular of the sun and the lamps, stored in the light target's alpha.
  Specular,
  /// Sun stored in the detail slots (`c_dir`), on their ground and tufts, in sixteen greys with darkened slot edges.
  ///
  /// Empty slots and everything above a slot's height show dim albedo grey.
  DetailSun,
  /// Hemisphere light stored in the detail slots (`c_hemi`), shown like `DetailSun`.
  DetailHemi,
  /// Lamp light stored in the detail slots (`c_r`, `c_g`, `c_b`) as one colour, shown like `DetailSun`.
  DetailLight,
  /// Standing cover of each AI map node: the mean of its four directions in sixteen greys, from black covered to white
  /// open.
  ///
  /// Cell edges are darkened. Points off the map or above a node show dim albedo grey.
  AiHighCover,
  /// Crouching cover of each AI map node, shown like `AiHighCover`.
  AiLowCover,
  /// Missing neighbours of each AI map node, shown like `AiHighCover`: green for none, then yellow, orange, red and
  /// dark red for four.
  AiLinks,
  /// Kind of surface stored in the G-buffer's flags, the first that matches at each pixel.
  ///
  /// Grass is light green, leaves and tree impostors are deep green, both dimmer where not lit as foliage. Self-lit
  /// surfaces are yellow, terrain is brown and steep parallax blue. Others are a dim grey of their albedo, and black
  /// means nothing is drawn.
  GBufferFlags,
  /// Masks of FSR: reactivity in red (motion apart from the background, or a plant moved by wind), disocclusion in
  /// green, and shading change in blue.
  FsrMasks,
  /// Trust of FSR in each pixel's history, from black for none to white for full, and red where the history restarts.
  FsrHistoryTrust,
  /// Thin-feature locks of FSR: lock strength in green, full where it protects the history from clamping, and new locks
  /// in red.
  FsrLocks,
  /// Strength at which FSR finds a pixel's luma flickering back to an earlier frame's, which protects its history.
  FsrLumaInstability,
  /// Share of each pixel that FSR takes from the current frame, from black for none to white for all.
  ///
  /// It is shown as a square root, which makes the usual small shares visible.
  FsrFrameShare,
}

impl RenderDebugView {
  /// Returns the view's number in the present shader.
  pub fn get_index(self) -> u32 {
    self as u32
  }

  /// Returns whether the view shows FSR's own targets, which makes FSR run whatever antialiasing is set.
  pub fn is_fsr(self) -> bool {
    matches!(
      self,
      Self::FsrMasks | Self::FsrHistoryTrust | Self::FsrLocks | Self::FsrLumaInstability | Self::FsrFrameShare
    )
  }
}
