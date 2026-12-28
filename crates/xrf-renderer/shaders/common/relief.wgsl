// Geometry of the parallax occlusion: the slope its march follows and the slide of what it shows as the eye moves, for
// the G-buffer, and its distance fade, shared with the wet pass so the water in the relief matches it.

// Share of the range over which the parallax occlusion fades out, at its end.
const RELIEF_FADE_SHARE: f32 = 0.2;

// Bias added to the eye's rise over the surface, which bounds the reach of a grazing look.
const RELIEF_GRAZING: f32 = 0.41;

// Returns the strength of the parallax occlusion at `distance`: one until the last part of `range`, zero at its end.
// Its depth, hollows and height blending all fade by it.
fn relief_fade(range: f32, distance: f32) -> f32 {
  return 1.0 - smoothstep(range * (1.0 - RELIEF_FADE_SHARE), range, distance);
}

// Returns the unit direction `to_eye` in the tangent space of a surface's axes. Axes blended across a triangle are not
// square to each other, so what they measure is brought back to a unit.
fn relief_eye(tangent: vec3<f32>, binormal: vec3<f32>, normal: vec3<f32>, to_eye: vec3<f32>) -> vec3<f32> {
  return normalize(vec3<f32>(dot(tangent, to_eye), dot(binormal, to_eye), dot(normal, to_eye)));
}

// Returns how far along the surface a march moves for one unit of depth, seen along `eye` (`relief_eye`).
fn relief_slope(eye: vec3<f32>) -> vec2<f32> {
  return -eye.xy / (abs(eye.z) + RELIEF_GRAZING);
}

// Returns the offset from where a march shows a relief's point on the drawn surface now to where it showed it before.
//
// The point lies `displacement` metres below the drawn surface. `to_eye` and `to_eye_before` are the unit directions to
// the eye now and then, in the space of the surface's axes. The march's bias bends its rays, so the point does not move
// in view as a solid one would.
fn relief_slide(tangent: vec3<f32>, binormal: vec3<f32>, normal: vec3<f32>, to_eye: vec3<f32>,
  to_eye_before: vec3<f32>, displacement: f32) -> vec3<f32> {
  let now: vec2<f32> = relief_slope(relief_eye(tangent, binormal, normal, to_eye));
  let before: vec2<f32> = relief_slope(relief_eye(tangent, binormal, normal, to_eye_before));
  let slide: vec2<f32> = (now - before) * displacement;

  return tangent * slide.x + binormal * slide.y;
}
