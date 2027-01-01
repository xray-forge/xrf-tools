// Darkening of a surface's colour by rain: the wet patch packs a wetness into its target, and the apply pass reads the
// factor on the albedo back from it.

// Share of its display value that a porous surface loses once soaked, where the reflections trace: a little under half
// of its light, as wet soil does. Then the range of gloss over which a surface passes from porous to one that keeps the
// water on top, and so its colour.
const SOAK_LOSS: f32 = 0.25;
const POROUS_GLOSS: vec2<f32> = vec2<f32>(0.3, 0.6);

// Returns the wetness to pack for a surface of a `wetness` from 0 to 1: the engine's, weighted by the albedo's
// brightness (`soaked`), or, where the reflections trace (`is_traced`), one that takes the same share of light from
// every porous surface (`SOAK_LOSS`), dark ground included. It is squared, since `wet_darkening` takes its root.
fn darkening_wetness(wetness: f32, soaked: f32, gloss: f32, is_traced: bool) -> f32 {
  let lost: f32 = SOAK_LOSS * wetness * (1.0 - smoothstep(POROUS_GLOSS.x, POROUS_GLOSS.y, gloss));

  return select(soaked, lost * lost, is_traced);
}

// Returns the factor on the albedo for a `packed` wetness, darker the wetter: the `gain` every surface has from the
// level's wetness brightens what is least wet, and no surface keeps less than the share `least`.
fn wet_darkening(packed: f32, least: f32, gain: f32) -> f32 {
  return max(1.0 - sqrt(packed) + gain, least);
}
