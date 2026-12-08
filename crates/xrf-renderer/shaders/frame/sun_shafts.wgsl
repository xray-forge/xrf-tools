#import "common/noise"
#import "common/camera"
#import "common/scene_light"
#import "common/lighting"
#import "common/sun_shadow"
#import "common/fullscreen"
#import "common/froxel"

// `accum_volumetric_sun` and `combine_volumetric`: the light the air scatters towards the camera where the sun reaches
// it, stepped along each ray from what it shows back to the camera through the sun's shadow, the steps jittered a pixel
// apart, at half the frame's size and brought up by depth; the sky as dense as the whole ray. Weighted towards the sun,
// in its colour, added to what the local lights' shafts gathered (`frame/volumetric_lights`), as both add up in
// `rt_Generic_2`, tonemapped together and added to the frame. Where the froxel volume draws, neither: what its
// froxels gathered along the view up to the pixel's depth, the sky's at its far end, added the same way. At the authored
// levels all of them join the frame's display values as the engine's do (`fs_sun_shafts_over`).

#import "generated/frame/sun_shafts"

// Closer than this along the view, metres, the air adds nothing: `depth > 0.3`.
const NEAR: f32 = 0.3;

// The light added to the scene, tonemapped, and to its high part, as `combine_volumetric.ps` adds to both.
struct ShaftsOutput {
  @location(0) low: vec4<f32>,
  @location(1) high: vec4<f32>,
};

// How much of the light the air scatters a ray from the camera to what a frame's texel shows gathers: its steps back
// through the sun's shadow, `(RAY_SAMPLES - J) / RAY_SAMPLES^2` of the way each, jittered by `noise`.
fn shafts_gathered(texel: vec2<i32>, depth: f32, density: f32, steps: f32, noise: f32) -> f32 {
  let point: vec3<f32> = camera_view_position(vec2<f32>(texel) + 0.5, depth);
  let to_world: mat4x4<f32> = transpose(camera.view);
  let step: vec3<f32> = point * ((steps - noise) / (steps * steps));
  let count: u32 = u32(steps);
  var at: vec3<f32> = point;
  var shown: f32 = 0.0;

  for (var index: u32 = 0u; index < count; index++) {
    if (-at.z > NEAR) {
      let world: vec3<f32> = (to_world * vec4<f32>(at, 0.0)).xyz + camera.position.xyz;

      shown += density / steps * sun_shadow_tap(shadow_maps, far_shadow_maps, frame_shadow_maps, shadows, world);
    }

    at -= step;
  }

  return shown;
}

// The frame's texel a half-size texel of the march stands for: the first of its two by two.
fn marched_texel(pixel: vec2<i32>) -> vec2<i32> {
  return min(pixel * 2, vec2<i32>(textureDimensions(depth_target)) - 1);
}

// The march at half the frame's size, the light shafts being soft: what each texel's frame texel gathers, the sky
// left to the composite, which knows it as dense as the whole ray.
@fragment
fn fs_sun_shafts_march(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let density: f32 = lighting.shafts.x;
  let steps: f32 = lighting.shafts.y;
  let texel: vec2<i32> = marched_texel(vec2<i32>(in.clip.xy));
  let depth: f32 = textureLoad(depth_target, texel, 0);

  if (density <= 0.0 || steps < 1.0 || depth <= 0.0) {
    return vec4<f32>(0.0);
  }

  return vec4<f32>(shafts_gathered(texel, depth, density, steps, gradient_noise(in.clip.xy)), 0.0, 0.0, 0.0);
}

// A half-size target brought up to a frame pixel, the march's or the volumetric lights': the four half-size texels
// about it by their bilinear share and how near the distance each one's frame texel shows lies to the pixel's, so the
// shafts keep to the edges the depth draws.
fn half_upsampled(source: texture_2d<f32>, pixel: vec2<f32>, distance: f32) -> vec4<f32> {
  let last: vec2<i32> = vec2<i32>(textureDimensions(source)) - 1;
  let at: vec2<f32> = pixel * 0.5 - 0.25;
  let base: vec2<f32> = floor(at);
  let fraction: vec2<f32> = at - base;
  var sum: vec4<f32> = vec4<f32>(0.0);
  var weights: f32 = 0.0;

  for (var corner: u32 = 0u; corner < 4u; corner++) {
    let offset: vec2<f32> = vec2<f32>(f32(corner & 1u), f32(corner >> 1u));
    let half_texel: vec2<i32> = clamp(vec2<i32>(base + offset), vec2<i32>(0), last);
    let texel: vec2<i32> = marched_texel(half_texel);
    let stored: f32 = textureLoad(depth_target, texel, 0);
    let there: f32 = select(1e6, -camera_view_position(vec2<f32>(texel) + 0.5, max(stored, 1e-7)).z, stored > 0.0);
    let bilinear: f32 = mix(1.0 - fraction.x, fraction.x, offset.x) * mix(1.0 - fraction.y, fraction.y, offset.y);
    let difference: f32 = abs(there - distance) / max(distance, 1e-3);
    let weight: f32 = (bilinear + 1e-4) / (difference * difference + 1e-3);

    sum += textureLoad(source, half_texel, 0) * weight;
    weights += weight;
  }

  return sum / max(weights, 1e-6);
}

// What the composite adds at a pixel: the sun's shafts, the shadowed lights' and the froxels' gathered light as light,
// or where `is_display_added` as the engine's display value they add to the frame's (`shaft`; the lights' shafts and
// the froxels gather it so at the authored levels, `volumetric_lights`, `froxel_inject`).
struct Composited {
  light: vec3<f32>,
  shaft: vec3<f32>,
};

fn composited(pixel: vec2<f32>, is_display_added: bool) -> Composited {
  let density: f32 = lighting.shafts.x;
  let steps: f32 = lighting.shafts.y;
  var light: vec3<f32> = vec3<f32>(0.0);
  var shaft: vec3<f32> = vec3<f32>(0.0);

  let depth: f32 = textureLoad(depth_target, vec2<i32>(pixel), 0);
  // The distance along the view the pixel shows, the sky's far off.
  let distance: f32 = select(1e6, -camera_view_position(pixel, max(depth, 1e-7)).z, depth > 0.0);

  // An empty texel stands in for a march or a volumetric light not drawn this frame.
  if (density > 0.0 && steps >= 1.0 && textureDimensions(shafts).x > 1u) {
    var shown: f32 = density;

    if (depth > 0.0) {
      shown = half_upsampled(shafts, floor(pixel), distance).r;
    }

    // Facing the sun weighs one, facing away a fifth: `0.8 * (0.5 * cos + 0.5) + 0.2`.
    let facing: f32 = 0.8 * (0.5 * -lighting.to_sun.z + 0.5) + 0.2;

    if (is_display_added) {
      shaft = shown * facing * lighting.summed_light.yzw;
    } else {
      light = authored_amount(shown * facing) * lighting.sun.rgb;
    }
  }

  if (textureDimensions(volumetric_lights).x > 1u) {
    let gathered: vec3<f32> = half_upsampled(volumetric_lights, floor(pixel), distance).rgb;

    if (is_display_added) {
      shaft += gathered;
    } else {
      light += gathered;
    }
  }

  // The froxels hold, at each, what was gathered up to its slice's far edge, so a depth reads half a slice short.
  if (froxels.size.w > 0.0) {
    let screen: vec2<f32> = pixel / camera.viewport.xy;
    let along: f32 = froxel_share(froxels, distance) - 0.5 / froxels.size.z;
    let gathered: vec3<f32> = textureSampleLevel(froxel_integrated, froxel_sampler, vec3<f32>(screen, along), 0.0).rgb;

    if (is_display_added) {
      shaft += gathered;
    } else {
      light += gathered;
    }
  }

  return Composited(light, shaft);
}

@fragment
fn fs_sun_shafts(in: FullscreenVarying) -> ShaftsOutput {
  let light: vec3<f32> = composited(in.clip.xy, false).light;

  // A pixel it adds nothing to is left out: the blend would read and write both targets over the whole frame for a few
  // lamps' cones.
  if (max(light.r, max(light.g, light.b)) <= 0.0) {
    discard;
  }

  let scale: f32 = frame_scale(lighting, exposure);

  return ShaftsOutput(vec4<f32>(scene_from_light(light, scale), 0.0), vec4<f32>(tonemap_high(light, scale), 0.0));
}

// The authored levels' composite, writing the frame over from its copy (`scene_before`): the engine adds its shafts to
// the combined image's display values (`combine_volumetric`) and the display decodes the sum, so they lift a pixel by
// `(d + s)^2.2 - d^2.2`, each channel its own, `d` the frame's display value in the engine's units, held to the
// tonemap's white as the engine's 8-bit image holds it, and `s` the shafts' or the froxels' in the lights' authored
// colours: decoded alone and added as light they would lift a low sun's shade a thirtieth as far, where half its red in
// the engine is its shafts'.
@fragment
fn fs_sun_shafts_over(in: FullscreenVarying) -> ShaftsOutput {
  let added: Composited = composited(in.clip.xy, true);
  let scale: f32 = frame_scale(lighting, exposure);
  let unit: f32 = scale * light_scale(lighting);
  let before: vec4<f32> = textureLoad(scene_before, vec2<i32>(in.clip.xy), 0);
  let shown: vec3<f32> = min(srgb_encoded(max(before.rgb, vec3<f32>(0.0)) / unit), vec3<f32>(1.0));
  let lifted: vec3<f32> = (srgb_decoded(shown + added.shaft) - srgb_decoded(shown)) * light_scale(lighting);
  let light: vec3<f32> = added.light + lifted;

  return ShaftsOutput(
    vec4<f32>(before.rgb + scene_from_light(light, scale), before.a),
    vec4<f32>(tonemap_high(light, scale), 0.0),
  );
}
