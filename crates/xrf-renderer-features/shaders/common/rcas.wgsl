// FidelityFX Super Resolution 1's robust contrast-adaptive sharpening (`ffx_fsr1.h`, MIT, `FsrRcasF`). RCAS expects
// display-encoded texels, or the reversible tonemap of linear light.

// Largest negative lobe, which keeps the sharpened pixel from ringing past its neighbours: `FSR_RCAS_LIMIT`.
const RCAS_LIMIT: f32 = 0.25 - 1.0 / 16.0;

// Sharpens the centre `e` by a lobe over its four neighbours `b`, `d`, `f` and `h`, as in `FsrRcasF`. The lobe is as
// strong as the five leave room for within `0..1`, times `sharpness`.
fn rcas_sharpen(b: vec3<f32>, d: vec3<f32>, e: vec3<f32>, f: vec3<f32>, h: vec3<f32>, sharpness: f32) -> vec3<f32> {
  let least: vec3<f32> = min(min(b, d), min(f, h));
  let most: vec3<f32> = max(max(b, d), max(f, h));
  // Room of each channel before it passes zero and one. The centre counts with its neighbours, since sharpening pushes
  // a centre outside their span furthest.
  let hit_min: vec3<f32> = min(least, e) / max(most * 4.0, vec3<f32>(1e-5));
  let hit_max: vec3<f32> = (1.0 - max(most, e)) / min(least * 4.0 - 4.0, vec3<f32>(-1e-5));
  let lobes: vec3<f32> = max(-hit_min, hit_max);
  let lobe: f32 = max(-RCAS_LIMIT, min(max(lobes.x, max(lobes.y, lobes.z)), 0.0)) * sharpness;

  return ((b + d + f + h) * lobe + e) / (lobe * 4.0 + 1.0);
}

// Runs `rcas_sharpen` over the reversible tonemap of linear light, limited to halfway from the brightest of its five
// taps to the tonemap's white.
//
// At full strength the result could reach white, which has no finite light when the tonemap is inverted. In linear
// light the limit is about twice a bright tap's own light and far more for a dark one.
fn rcas_sharpen_held(
  b: vec3<f32>,
  d: vec3<f32>,
  e: vec3<f32>,
  f: vec3<f32>,
  h: vec3<f32>,
  sharpness: f32
) -> vec3<f32> {
  let brightest: vec3<f32> = max(max(max(b, d), max(f, h)), e);
  let room: f32 = (1.0 + max(brightest.r, max(brightest.g, brightest.b))) * 0.5;

  return clamp(rcas_sharpen(b, d, e, f, h, sharpness), vec3<f32>(0.0), vec3<f32>(room));
}

// The reversible tonemap `c / (1 + max(c))`, which brings linear light into `0..1`.
fn reversible_tonemap(color: vec3<f32>) -> vec3<f32> {
  return color / (1.0 + max(color.r, max(color.g, color.b)));
}

// Undoes `reversible_tonemap`: `c / (1 - max(c))`.
fn reversible_tonemap_undone(color: vec3<f32>) -> vec3<f32> {
  return color / max(1.0 - max(color.r, max(color.g, color.b)), 1e-4);
}

// Sharpens a frame's texel `e` by its four neighbours, as the frame stores them: linear light goes through the
// reversible tonemap and back, and display-encoded values are sharpened as they are.
fn rcas_sharpen_stored(
  b: vec3<f32>,
  d: vec3<f32>,
  e: vec3<f32>,
  f: vec3<f32>,
  h: vec3<f32>,
  sharpness: f32,
  is_linear: bool
) -> vec3<f32> {
  if (!is_linear) {
    return rcas_sharpen(b, d, e, f, h, sharpness);
  }

  return reversible_tonemap_undone(rcas_sharpen_held(reversible_tonemap(b), reversible_tonemap(d),
    reversible_tonemap(e), reversible_tonemap(f), reversible_tonemap(h), sharpness));
}
