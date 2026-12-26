#import "common/lighting"
#import "common/sky_box"
#import "common/sky_clouds"

// The weather's sky as the engine draws it: both keyframes' cubes through the half box of `RenderSky`, the irradiance
// cubes `hmodel` samples, and the clouds' dome, each read with the frame's lighting.

// Bindings: both keyframes' cubes, irradiance cubes and clouds; a linear clamped sampler for the sky and a trilinear
// repeating one for the clouds; the environment cubes; and the sun's sprite (`sun_texture`).
#import "generated/common/sky"
#import "common/math"

// Returns the share of the sky along a world direction that is the cubes above the fold, not the averaged rim under it.
fn sky_above_fold(state: Lighting, direction: vec3<f32>) -> f32 {
  return sky_box_above_fold(sky_box_direction(direction, state.sky_params.x));
}

// Returns the sky without clouds along a world direction as its shown colour (`sky_box_shown`).
fn sky_color(state: Lighting, direction: vec3<f32>, scale: f32) -> vec3<f32> {
  return sky_box_shown(direction, state, sky_cube_0, sky_cube_1, sky_clamp, scale);
}

// Returns the sky `below` with the clouds of `RenderClouds` over it by their cover (`sky_clouds_layer`).
fn sky_with_clouds(state: Lighting, direction: vec3<f32>, below: vec3<f32>, scale: f32) -> vec3<f32> {
  return sky_clouds_over(state, direction, below, sky_clouds_0, sky_clouds_1, sky_repeat, scale);
}

// Returns the sun's sprite along a view space direction, to add to the sky before the clouds, as `dxLensFlareRender`
// does. It is a quad facing the view about the sun on a plane ahead of the camera, with its first texel to the right
// and up, times the sun's colour and alpha (`srcalpha, one`).
fn sky_sun_sprite(state: Lighting, toward: vec3<f32>) -> vec3<f32> {
  let sprite: vec4<f32> = state.sun_sprite;
  let sun_ahead: f32 = -state.to_sun.z;
  let ahead: f32 = -toward.z;

  if (sprite.w <= 0.0 || sun_ahead <= 0.01 || ahead <= 0.0) {
    return vec3<f32>(0.0);
  }

  let offset: vec2<f32> = (toward.xy / ahead - state.to_sun.xy / sun_ahead) / sprite.w;

  if (any(abs(offset) >= vec2<f32>(1.0))) {
    return vec3<f32>(0.0);
  }

  let texel: vec4<f32> = textureSampleLevel(sky_sun, sky_clamp, (1.0 - offset) * 0.5, 0.0);

  return texel.rgb * texel.a * sprite.rgb;
}

// Returns the shown sky with its clouds along a world direction, without the sun's sprite.
fn sky_shown(state: Lighting, direction: vec3<f32>, scale: f32) -> vec3<f32> {
  return sky_with_clouds(state, direction, sky_color(state, direction, scale), scale);
}

// Returns the haze map's coordinates of a unit world direction: the bearing across, the height from the nadir up.
fn sky_haze_coordinates(direction: vec3<f32>) -> vec2<f32> {
  return vec2<f32>(
    atan2(direction.x, direction.z) / (PI * 2.0) + 0.5,
    asin(clamp(direction.y, -1.0, 1.0)) / PI + 0.5,
  );
}

// Returns the sky as drawn behind a pixel: the cubes, the sun's sprite on them, and the clouds over both.
fn sky_drawn(state: Lighting, direction: vec3<f32>, toward: vec3<f32>, scale: f32) -> vec3<f32> {
  let below: vec3<f32> = sky_color(state, direction, scale) + sky_sun_sprite(state, toward);

  return sky_with_clouds(state, direction, below, scale);
}

// Returns the sky's haze along a world direction from the haze map: the drawn sky with its clouds, blurred past any
// shape. Below the horizon it is the horizon's haze.
fn sky_haze(haze: texture_2d<f32>, direction: vec3<f32>) -> vec3<f32> {
  let lifted: vec3<f32> = normalize(vec3<f32>(direction.x, max(direction.y, 0.0), direction.z));
  let coordinates: vec2<f32> = sky_haze_coordinates(lifted);
  // The map wraps around the compass but not from the zenith to the nadir.
  let rows: f32 = f32(textureDimensions(haze).y);

  return textureSampleLevel(
    haze,
    sky_repeat,
    vec2<f32>(coordinates.x, clamp(coordinates.y, 0.5 / rows, 1.0 - 0.5 / rows)),
    0.0,
  ).rgb;
}

// Returns the sky the far ground stands against where the height fog fades it only past a share: the drawn sky with the
// horizon in place of the rim under the fold (`sky_box_horizon_lit`), or the horizon's haze there with `is_hazed`.
fn sky_over_ground(state: Lighting, haze: texture_2d<f32>, direction: vec3<f32>, toward: vec3<f32>, scale: f32,
  is_hazed: bool) -> vec3<f32> {
  let lit: vec3<f32> = sky_box_horizon_lit(direction, state, sky_cube_0, sky_cube_1, sky_clamp);
  let below: vec3<f32> = sky_box_scaled(lit, state, scale) + sky_sun_sprite(state, toward);
  let shown: vec3<f32> = sky_with_clouds(state, direction, below, scale);

  if (!is_hazed) {
    return shown;
  }

  return mix(sky_haze(haze, direction), shown, sky_above_fold(state, direction));
}

// Returns the sky the distance fades into.
//
// It is the sky drawn behind it. With `is_hazed` it is the haze above the fold, so no cloud's shape shows on a far
// hill, and the drawn rim under it, so the fade meets the sky exactly. Where the height fog fades only past a share, it
// is `sky_over_ground`, or the haze all round with `is_hazed`.
fn sky_behind(state: Lighting, haze: texture_2d<f32>, direction: vec3<f32>, toward: vec3<f32>, scale: f32,
  is_hazed: bool) -> vec3<f32> {
  if (state.sky_fade.w > 0.5) {
    if (is_hazed) {
      return sky_haze(haze, direction);
    }

    return sky_over_ground(state, haze, direction, toward, scale, false);
  }

  let shown: vec3<f32> = sky_drawn(state, direction, toward, scale);

  if (!is_hazed) {
    return shown;
  }

  return mix(shown, sky_haze(haze, direction), sky_above_fold(state, direction));
}
