#import "common/lighting"

// The half box `RenderSky` draws a sky cube through, the lookup of every other cube, and the sky read through both.

// Height at which the box's sides fold, just under the horizon (`hbox_verts`), and the height its lower half samples,
// below the bottom face, so that all of it reads the cube's bottom rim.
const BOX_HORIZON: f32 = -0.01;
const BOX_BOTTOM: f32 = -1.01;

// Returns the engine-space direction to look a cube up by, from a renderer-space one: `z` negated and no rotation.
//
// `sky_rotation` turns only the sky box (`mSky.rotateY` in `dxEnvironmentRender`). Water's `s_env0` and `s_env1` and a
// model's `s_env` are sampled by the plain world direction (`water.ps`, `calc_envmap`, `model_env_lq`).
fn cube_lookup(direction: vec3<f32>) -> vec3<f32> {
  return vec3<f32>(direction.x, direction.y, -direction.z);
}

// Returns a renderer-space direction in the sky box's own axes: the cube lookup, turned back by the box's
// `rotateY(sky_rotation)`.
fn sky_box_direction(direction: vec3<f32>, rotation: f32) -> vec3<f32> {
  let engine: vec3<f32> = cube_lookup(direction);
  let x: f32 = engine.x;
  let z: f32 = engine.z;
  let c: f32 = cos(rotation);
  let s: f32 = sin(rotation);

  return vec3<f32>(x * c - z * s, direction.y, x * s + z * c);
}

// Returns the cube coordinate `hbox_verts` gives a direction. The top face is unchanged, each side's whole height is
// folded into the sky above the horizon, and everything below reads the bottom rim, where a cube's haze is painted.
fn sky_box_lookup(box: vec3<f32>) -> vec3<f32> {
  let side: f32 = max(abs(box.x), abs(box.z));
  let height: f32 = box.y / side;
  // Each side has two bands, linear in the face's plane as its vertices interpolate.
  let upper: f32 = -1.0 + (height - BOX_HORIZON) * (2.0 / (1.0 - BOX_HORIZON));
  let lower: f32 = BOX_BOTTOM + (height + 1.0) * ((-1.0 - BOX_BOTTOM) / (1.0 + BOX_HORIZON));
  let on_side: vec3<f32> = vec3<f32>(box.x / side, select(lower, upper, height >= BOX_HORIZON), box.z / side);
  let on_bottom: vec3<f32> = vec3<f32>(box.x / -box.y, BOX_BOTTOM, box.z / -box.y);

  return select(select(on_side, on_bottom, -box.y > side), box, box.y > side);
}

// Returns the sky that traced reflections and refractive water reflect along a renderer-space direction: turned as the
// box is, raised to fill a reflection's perspective, with both keyframes' cubes blended and tinted by the sky's colour.
fn reflected_sky(
  direction: vec3<f32>,
  lighting: Lighting,
  sky_cube_0: texture_cube<f32>,
  sky_cube_1: texture_cube<f32>,
  sky_clamp: sampler,
) -> vec3<f32> {
  var turned: vec3<f32> = sky_box_direction(direction, lighting.sky_params.x);

  turned.y = (turned.y - max(cos(turned.x) * 0.65, cos(turned.z) * 0.65)) * 2.1 + 0.35;

  return saturate(lighting.sky.rgb) * sky_cubes_blended(lighting, sky_cube_0, sky_cube_1, sky_clamp, turned);
}

// Height above the fold, over the side, at which the averaged rim has faded back to single taps.
const HAZE_TOP: f32 = 0.04;

// Taps the rim is averaged over, and the angle between two: two texels of a 512 face, about 24 in all.
const RIM_TAPS: i32 = 13;
const RIM_TAP_ANGLE: f32 = 0.35 * 3.14159265 / 180.0;

// Returns both cubes at a cube coordinate at their top level, by the sky's blend. Every read that shows the sky's cubes
// or lights by their irradiance goes through here.
fn sky_cubes_blended(state: Lighting, cube_0: texture_cube<f32>, cube_1: texture_cube<f32>, cube_sampler: sampler,
  lookup: vec3<f32>) -> vec3<f32> {
  return mix(
    textureSampleLevel(cube_0, cube_sampler, lookup, 0.0).rgb,
    textureSampleLevel(cube_1, cube_sampler, lookup, 0.0).rgb,
    state.sky.w,
  );
}

// Returns both cubes along a renderer-space direction, without the sky's rotation or colour: the picture that surfaces
// reflect, or the irradiance that lights them.
fn sky_picture(state: Lighting, cube_0: texture_cube<f32>, cube_1: texture_cube<f32>, cube_sampler: sampler,
  direction: vec3<f32>) -> vec3<f32> {
  return sky_cubes_blended(state, cube_0, cube_1, cube_sampler, cube_lookup(direction));
}

// Returns the cubes about a box direction under the fold, averaged around the compass so the rim's texels do not show.
fn sky_cubes_rim(state: Lighting, cube_0: texture_cube<f32>, cube_1: texture_cube<f32>, cube_sampler: sampler,
  box: vec3<f32>) -> vec3<f32> {
  var sum: vec3<f32> = vec3<f32>(0.0);

  for (var tap: i32 = 0; tap < RIM_TAPS; tap++) {
    let angle: f32 = (f32(tap) - f32(RIM_TAPS - 1) * 0.5) * RIM_TAP_ANGLE;
    let c: f32 = cos(angle);
    let s: f32 = sin(angle);
    let turned: vec3<f32> = vec3<f32>(box.x * c - box.z * s, box.y, box.x * s + box.z * c);

    sum += sky_cubes_blended(state, cube_0, cube_1, cube_sampler, sky_box_lookup(turned));
  }

  return sum / f32(RIM_TAPS);
}

// Returns the share of the sky along a box direction that is the cubes above the fold, not the averaged rim under it.
fn sky_box_above_fold(box: vec3<f32>) -> f32 {
  return smoothstep(BOX_HORIZON, HAZE_TOP, box.y / max(abs(box.x), abs(box.z)));
}

// Returns the sky's light along a box direction, before the engine's scale and curve: the cubes through the half box
// and, under the fold, the rim averaged about the direction `rim`, times the sky's colour.
fn sky_box_lit_about(box: vec3<f32>, rim: vec3<f32>, state: Lighting, cube_0: texture_cube<f32>,
  cube_1: texture_cube<f32>, cube_sampler: sampler) -> vec3<f32> {
  let above: f32 = sky_box_above_fold(box);
  var color: vec3<f32> = sky_cubes_blended(state, cube_0, cube_1, cube_sampler, sky_box_lookup(box));

  // Below the fold a column of pixels reads one texel of the bottom rim, which would show its compression noise as
  // streaks.
  if (above < 1.0) {
    color = mix(sky_cubes_rim(state, cube_0, cube_1, cube_sampler, rim), color, above);
  }

  return color * state.sky.rgb;
}

// Returns the sky's light along a renderer-space direction, before the engine's scale and curve, with the rim averaged
// under the fold.
fn sky_box_lit(direction: vec3<f32>, state: Lighting, cube_0: texture_cube<f32>, cube_1: texture_cube<f32>,
  cube_sampler: sampler) -> vec3<f32> {
  let box: vec3<f32> = sky_box_direction(direction, state.sky_params.x);

  return sky_box_lit_about(box, box, state, cube_0, cube_1, cube_sampler);
}

// Returns the sky's light as in `sky_box_lit`, but with the horizon just above the fold in place of the rim under it,
// for the far ground under the height fog.
fn sky_box_horizon_lit(direction: vec3<f32>, state: Lighting, cube_0: texture_cube<f32>, cube_1: texture_cube<f32>,
  cube_sampler: sampler) -> vec3<f32> {
  let box: vec3<f32> = sky_box_direction(direction, state.sky_params.x);
  let horizon: vec3<f32> = vec3<f32>(box.x, max(box.y, HAZE_TOP * max(abs(box.x), abs(box.z))), box.z);

  return sky_box_lit_about(box, horizon, state, cube_0, cube_1, cube_sampler);
}

// Returns the direction of a cube face's texel, with the faces in the order +x, -x, +y, -y, +z, -z and `v` down the
// texels.
fn cube_face_direction(face: u32, uv: vec2<f32>) -> vec3<f32> {
  let st: vec2<f32> = uv * 2.0 - 1.0;

  switch (face) {
    case 0u: {
      return normalize(vec3<f32>(1.0, -st.y, -st.x));
    }
    case 1u: {
      return normalize(vec3<f32>(-1.0, -st.y, st.x));
    }
    case 2u: {
      return normalize(vec3<f32>(st.x, 1.0, st.y));
    }
    case 3u: {
      return normalize(vec3<f32>(st.x, -1.0, -st.y));
    }
    case 4u: {
      return normalize(vec3<f32>(st.x, -st.y, 1.0));
    }
    default: {
      return normalize(vec3<f32>(-st.x, -st.y, -1.0));
    }
  }
}
