#import "common/lighting"
#import "common/sky_box"

// The sky as the engine shows it, with the clouds of `RenderClouds` over it (`clouds.vs`, `clouds.ps`), and the same as
// light for reflections. The textures are arguments, so each pass that draws or reflects the sky binds its own.

// Scale of the dome `RenderClouds` draws around the camera, `mScale.scale(10, 0.4f, 10)`.
const DOME_WIDTH: f32 = 10.0;
const DOME_HEIGHT: f32 = 0.4;

// `CLOUD_TILE0` and `CLOUD_TILE1` (`shared/cloudconfig.h`). The layers' drift is `LightingUniform::cloud_drift`.
const CLOUD_TILE_0: f32 = 0.7;
const CLOUD_TILE_1: f32 = 2.8;

// Power of the clouds' fade to the horizon, `pow(v.p.y, 25)` in `clouds.vs`.
const CLOUD_FADE: f32 = 25.0;

// Returns the sky without clouds along a world direction as its shown colour: the cubes through the half box, times
// `sky_color` and the exposure's `scale`. It skips the tonemap as vanilla's `sky2.ps` does, or goes through it as the
// extended engine's does.
fn sky_box_shown(direction: vec3<f32>, state: Lighting, cube_0: texture_cube<f32>, cube_1: texture_cube<f32>,
  cube_sampler: sampler, scale: f32) -> vec3<f32> {
  return sky_box_scaled(sky_box_lit(direction, state, cube_0, cube_1, cube_sampler), state, scale);
}

// Returns the sky's light `lit` as its shown colour at `scale`, past the tonemap or through it.
//
// Under the physical light the picture is decoded into light before it is exposed, and written so that
// `scene_from_shown` gives that light back. The sky then follows the exposure linearly, like the ground.
fn sky_box_scaled(lit: vec3<f32>, state: Lighting, scale: f32) -> vec3<f32> {
  let is_curved: bool = state.engine.x > 0.5;
  let factor: f32 = select(SKY_FACTOR, CURVED_SKY_FACTOR, is_curved);

  if (is_lighting_physical(state)) {
    return sky_picture_shown(lit * factor, scale);
  }

  if (is_curved) {
    return tonemap(lit * factor, scale);
  }

  return lit * scale * factor;
}

// Returns a sky picture (its cubes or clouds) as linear lighting shows it at `scale`: decoded into light, exposed, and
// written as the shown colour that `scene_from_shown` takes back to that light.
fn sky_picture_shown(picture: vec3<f32>, scale: f32) -> vec3<f32> {
  return srgb_encoded(tonemap(srgb_decoded(max(picture, vec3<f32>(0.0))) * scale, 1.0));
}

// Returns the clouds along a world direction: two scrolling layers of both keyframes' textures tiled over the dome,
// times the clouds' colour, and in `a` their cover, faded to the horizon.
fn sky_clouds_layer(state: Lighting, direction: vec3<f32>, clouds_0: texture_2d<f32>, clouds_1: texture_2d<f32>,
  repeat: sampler) -> vec4<f32> {
  let box: vec3<f32> = sky_box_direction(direction, state.sky_params.y);
  // Unit hemisphere point (`v.p`) that the dome's scale puts along the direction.
  let dome: vec3<f32> = normalize(vec3<f32>(box.x / DOME_WIDTH, box.y / DOME_HEIGHT, box.z / DOME_WIDTH));
  let first: vec2<f32> = dome.xz * CLOUD_TILE_0 + state.cloud_drift.xy;
  let second: vec2<f32> = dome.xz * CLOUD_TILE_1 + state.cloud_drift.zw;
  let texel: vec4<f32> = mix(
    textureSampleLevel(clouds_0, repeat, first, 0.0) + textureSampleLevel(clouds_0, repeat, second, 0.0),
    textureSampleLevel(clouds_1, repeat, first, 0.0) + textureSampleLevel(clouds_1, repeat, second, 0.0),
    state.sky.w,
  );
  let color: vec4<f32> = state.clouds * texel;

  return vec4<f32>(color.rgb, saturate(color.a * pow(max(dome.y, 0.0), CLOUD_FADE)));
}

// Returns the sky `below` with its clouds over it by their cover, as the frame shows it.
fn sky_clouds_over(state: Lighting, direction: vec3<f32>, below: vec3<f32>, clouds_0: texture_2d<f32>,
  clouds_1: texture_2d<f32>, repeat: sampler, scale: f32) -> vec3<f32> {
  let clouds: vec4<f32> = sky_clouds_layer(state, direction, clouds_0, clouds_1, repeat);

  let shown: vec3<f32> = select(clouds.rgb * scale, sky_picture_shown(clouds.rgb, scale), is_lighting_physical(state));

  return mix(below, shown, clouds.a);
}

// Returns the sky's light along a renderer-space direction in the engine's units, clouds included, so its reflection
// adds what the frame's own sky would. The reader of the cube it is kept in applies the light's scale.
//
// The shown sky is taken back through the engine's tonemap under every display. The inverse of AgX's or PBR Neutral's
// view (`picture_for_display`) would depend on the frame's exposure, which a kept cube outlives, and PBR Neutral's
// shoulder inverts a near-white glow without bound.
fn sky_light(direction: vec3<f32>, state: Lighting, cube_0: texture_cube<f32>, cube_1: texture_cube<f32>,
  cube_sampler: sampler, clouds_0: texture_2d<f32>, clouds_1: texture_2d<f32>, repeat: sampler,
  scale: f32) -> vec3<f32> {
  let below: vec3<f32> = sky_box_shown(direction, state, cube_0, cube_1, cube_sampler, scale);
  let shown: vec3<f32> = sky_clouds_over(state, direction, below, clouds_0, clouds_1, repeat, scale);

  return sky_as_light(shown, scale, state.reflections.w, is_lighting_physical(state));
}
