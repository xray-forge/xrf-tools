// Distance fade of the parallax occlusion, shared by the G-buffer's march and the wet pass so the water in the relief
// matches it.

// Share of the range over which the parallax occlusion fades out, at its end.
const RELIEF_FADE_SHARE: f32 = 0.2;

// Returns the strength of the parallax occlusion at `distance`: one until the last part of `range`, zero at its end.
// Its depth, hollows and height blending all fade by it.
fn relief_fade(range: f32, distance: f32) -> f32 {
  return 1.0 - smoothstep(range * (1.0 - RELIEF_FADE_SHARE), range, distance);
}
