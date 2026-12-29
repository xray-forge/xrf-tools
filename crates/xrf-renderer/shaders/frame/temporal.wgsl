#import "common/camera"
#import "common/fullscreen"
#import "common/luminance"
#import "common/reactive"

// Temporal resolve after Karis's "High Quality Temporal Supersampling". It blends this frame's jittered samples with
// the history reprojected to each pixel and clipped to the colours around it, and upscales as TAAU where the frame is
// smaller than the history. Motion comes from the motion target, or from the camera and depth where nothing is drawn.
//
// Water, translucent surfaces and particles have the motion and depth of what is behind them, so where they changed the
// frame the history counts for less and is clipped tighter, like FSR's reactive mask.

// This frame and its depth, the history (colour, then distance along the view, zero where nothing is drawn) with its
// sampler, the matrices that reproject it, and the G-buffer's motion target.
#import "generated/frame/temporal"

// Difference in distance, as a share of it, within which the history is still the same surface.
const DISTANCE_TOLERANCE: f32 = 0.1;
// Motion in output pixels at which the history counts for nothing.
const MAX_MOTION: f32 = 128.0;
// Factor of `exp(-2.29 x²)`, Karis's fit of a Blackman-Harris window one pixel wide.
const WINDOW: f32 = -2.29;
const NEIGHBOURS: f32 = 9.0;
// Least share of this frame in a fully reactive pixel, and the factor on its history's clip box.
const REACTIVE_WEIGHT: f32 = 0.5;
const REACTIVE_CLIP: f32 = 0.5;
// Flicker is a pixel's jump against its history relative to their brightness: the rate at which it is followed, the
// gain to full flicker, and at full flicker in place the factors on the clip box and on this frame's share. They let
// the history settle where the jittered samples swing, as on a swaying blade's edge.
const FLICKER_RATE: f32 = 0.2;
const FLICKER_GAIN: f32 = 8.0;
const FLICKER_CLIP: f32 = 3.0;
const FLICKER_WEIGHT: f32 = 0.25;
// Upscaled, a surface at rest gathers its detail over more frames: the motion in output pixels that ends its rest, the
// gain from the upscale past 1 to the full effect, and the factor on this frame's share.
const REST_MOTION: f32 = 0.1;
const REST_UPSCALE_GAIN: f32 = 2.0;
const REST_WEIGHT: f32 = 0.8;

// Returns how much the surfaces drawn over the opaque frame changed a texel, from 0 to 1.
fn reactive_at(at: vec2<f32>, size: vec2<f32>) -> f32 {
  let texel: vec2<i32> = vec2<i32>(clamp(at, vec2<f32>(0.0), size - 1.0));
  let over: vec3<f32> = max(textureLoad(frame, texel, 0).rgb, vec3<f32>(0.0));
  let under: vec3<f32> = max(textureLoad(opaque, texel, 0).rgb, vec3<f32>(0.0));

  return reactive_change(over, under);
}

fn load_frame(at: vec2<f32>, size: vec2<f32>) -> vec3<f32> {
  return max(textureLoad(frame, vec2<i32>(clamp(at, vec2<f32>(0.0), size - 1.0)), 0).rgb, vec3<f32>(0.0));
}

fn load_depth(at: vec2<f32>, size: vec2<f32>) -> f32 {
  return textureLoad(depth_target, vec2<i32>(clamp(at, vec2<f32>(0.0), size - 1.0)), 0);
}

// Returns the world position of a drawn texel at a depth.
fn world_at(texel: vec2<f32>, depth: f32) -> vec3<f32> {
  let rotation: mat3x3<f32> = transpose(mat3x3<f32>(camera.view[0].xyz, camera.view[1].xyz, camera.view[2].xyz));

  return rotation * camera_view_position(texel + 0.5, depth) + camera.position.xyz;
}

// Projects a world point to texture coordinates.
fn to_uv(view_projection: mat4x4<f32>, world: vec3<f32>) -> vec2<f32> {
  let clip: vec4<f32> = view_projection * vec4<f32>(world, 1.0);
  let ndc: vec2<f32> = clip.xy / clip.w;

  return vec2<f32>(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
}

// Clips the history towards the neighbourhood's mean onto its colour box (Playdead's `clip_aabb`), so a colour that is
// no longer around does not trail.
fn clipped(color: vec3<f32>, mean: vec3<f32>, minimum: vec3<f32>, maximum: vec3<f32>) -> vec3<f32> {
  let center: vec3<f32> = clamp(mean, minimum, maximum);
  let extent: vec3<f32> = (maximum - minimum) * 0.5 + 1e-7;
  let offset: vec3<f32> = color - center;
  let units: vec3<f32> = abs(offset / extent);
  let reach: f32 = max(units.x, max(units.y, units.z));

  return select(color, center + offset / reach, reach > 1.0);
}

// Samples the history with a Catmull-Rom filter in five bilinear fetches. A plain bilinear read would blur a moving
// view more with every frame.
fn catmull_rom(at: vec2<f32>, size: vec2<f32>) -> vec3<f32> {
  let position: vec2<f32> = at * size;
  let center: vec2<f32> = floor(position - 0.5) + 0.5;
  let f: vec2<f32> = position - center;
  let w0: vec2<f32> = f * (f * (f * -0.5 + 1.0) - 0.5);
  let w1: vec2<f32> = f * f * (f * 1.5 - 2.5) + 1.0;
  let w2: vec2<f32> = f * (f * (f * -1.5 + 2.0) + 0.5);
  let w3: vec2<f32> = f * f * (f * 0.5 - 0.5);
  let w12: vec2<f32> = w1 + w2;
  let at0: vec2<f32> = (center - 1.0) / size;
  let at3: vec2<f32> = (center + 2.0) / size;
  let at12: vec2<f32> = (center + w2 / w12) / size;
  var total: vec4<f32> = vec4<f32>(0.0);

  total += vec4<f32>(textureSampleLevel(history, history_sampler, vec2<f32>(at12.x, at0.y), 0.0).rgb, 1.0)
    * (w12.x * w0.y);
  total += vec4<f32>(textureSampleLevel(history, history_sampler, vec2<f32>(at0.x, at12.y), 0.0).rgb, 1.0)
    * (w0.x * w12.y);
  total += vec4<f32>(textureSampleLevel(history, history_sampler, at12, 0.0).rgb, 1.0) * (w12.x * w12.y);
  total += vec4<f32>(textureSampleLevel(history, history_sampler, vec2<f32>(at3.x, at12.y), 0.0).rgb, 1.0)
    * (w3.x * w12.y);
  total += vec4<f32>(textureSampleLevel(history, history_sampler, vec2<f32>(at12.x, at3.y), 0.0).rgb, 1.0)
    * (w12.x * w3.y);

  return max(total.rgb / max(total.w, 1e-5), vec3<f32>(0.0));
}

// The resolved frame, which is the next history, and the pixel's flicker.
struct TemporalTargets {
  @location(0) resolved: vec4<f32>,
  @location(1) flicker: f32,
};

// Blends this frame with the history, each weighted down by its brightness so a bright sample does not flicker.
fn blended(current: vec3<f32>, previous: vec3<f32>, weight: f32) -> vec3<f32> {
  let current_weight: f32 = weight / (luminance(current) + 1.0);
  let previous_weight: f32 = (1.0 - weight) / (luminance(previous) + 1.0);

  return (current * current_weight + previous * previous_weight) / max(current_weight + previous_weight, 1e-5);
}

@fragment
fn fs_temporal(in: FullscreenVarying) -> TemporalTargets {
  let input_size: vec2<f32> = vec2<f32>(textureDimensions(frame));
  let output_size: vec2<f32> = vec2<f32>(textureDimensions(history));
  // Output pixels per drawn pixel, 1 when not upscaling.
  let upscale: f32 = output_size.x / input_size.x;
  let jitter: vec2<f32> = temporal.params.xy;
  let uv: vec2<f32> = in.clip.xy / output_size;
  let position: vec2<f32> = uv * input_size;
  // Drawn texel whose jittered sample is nearest this pixel's centre.
  let nearest: vec2<f32> = floor(position - jitter);

  // Take the motion of the nearest surface around, so an edge's history moves with the edge and not its background.
  var closest_depth: f32 = 0.0;
  var closest: vec2<f32> = nearest;

  for (var index: i32 = 0; index < 9; index++) {
    let at: vec2<f32> = nearest + vec2<f32>(f32(index % 3 - 1), f32(index / 3 - 1));
    let depth: f32 = load_depth(at, input_size);

    if (depth > closest_depth) {
      closest_depth = depth;
      closest = at;
    }
  }

  // Identify the surface by the nearest one around, like the motion. The pixel's own texel flips between a blade and
  // its background with the jitter, which would drop the history at every thin edge.
  let is_drawn: bool = closest_depth > 0.0;
  let distance: f32 = -camera_view_position(closest + 0.5, closest_depth).z;
  let moving: vec3<f32> = world_at(closest, closest_depth);
  let surface_motion: vec2<f32> = textureLoad(motion_target, vec2<i32>(clamp(closest, vec2<f32>(0.0),
    input_size - 1.0)), 0).xy;
  let moved: vec2<f32> = select(to_uv(temporal.current, moving) - to_uv(temporal.previous, moving), surface_motion,
    closest_depth > 0.0);
  let before: vec2<f32> = uv - moved;

  // The history is valid where its distance matches this point's distance in the last frame.
  let is_inside: bool = all(before >= vec2<f32>(0.0)) && all(before <= vec2<f32>(1.0));
  let history_texel: vec2<i32> = vec2<i32>(clamp(floor(before * output_size), vec2<f32>(0.0), output_size - 1.0));
  let history_distance: f32 = textureLoad(history, history_texel, 0).a;
  let expected: f32 = -(temporal.previous_view * vec4<f32>(moving, 1.0)).z;
  let is_same_surface: bool = select(history_distance <= 0.0,
    abs(history_distance - expected) <= expected * DISTANCE_TOLERANCE, is_drawn);
  // Convert the history to this frame's pre-exposure, so an adapting exposure does not lag. A NaN in it would never
  // leave the pixel, so it is rejected.
  let history_color: vec3<f32> = catmull_rom(before, output_size) * temporal.exposure.x;
  let is_valid: bool = temporal.params.z > 0.5 && is_inside && is_same_surface && all(history_color == history_color);

  let motion: f32 = length(moved * output_size);
  let motion_share: f32 = saturate(motion / MAX_MOTION);
  let flickered: f32 = textureLoad(flicker_history, history_texel, 0).r;
  let reactive: f32 = reactive_at(nearest, input_size);
  // How far the history may be relied on: not at all where it is rejected or drawn over.
  let kept: f32 = select(0.0, 1.0 - reactive, is_valid);
  let resting: f32 = kept * saturate((upscale - 1.0) * REST_UPSCALE_GAIN) * (1.0 - saturate(motion / REST_MOTION));
  let steady: f32 = kept * (1.0 - motion_share) * (1.0 - saturate(flickered * FLICKER_GAIN));
  // Upscaled, the window narrows from a drawn texel to an output pixel where the history holds the rest, so this frame
  // adds only the detail its samples landed on. In motion it widens again with the pixel's flicker and speed.
  let window: f32 = WINDOW * mix(1.0, upscale * upscale, max(steady, resting));

  // This frame's colour at the pixel's centre, and the spread of colours around it.
  var sum: vec3<f32> = vec3<f32>(0.0);
  var weights: f32 = 0.0;
  var moment: vec3<f32> = vec3<f32>(0.0);
  var moment_squared: vec3<f32> = vec3<f32>(0.0);

  for (var index: i32 = 0; index < 9; index++) {
    let at: vec2<f32> = nearest + vec2<f32>(f32(index % 3 - 1), f32(index / 3 - 1));
    let color: vec3<f32> = load_frame(at, input_size);
    let offset: vec2<f32> = position - (at + 0.5 + jitter);
    let weight: f32 = exp(dot(offset, offset) * window);

    sum += color * weight;
    weights += weight;
    moment += color;
    moment_squared += color * color;
  }

  let current: vec3<f32> = sum / max(weights, 1e-5);
  let mean: vec3<f32> = moment / NEIGHBOURS;
  // The clip box is wider while still, to keep a sub-pixel edge's history, and tighter in motion, so nothing trails.
  let still: f32 = (1.0 - motion_share) * (1.0 - motion_share);
  // Flicker: this frame's jump against the history, blended into the last frame's.
  let jump: f32 = abs(luminance(current) - luminance(history_color)) /
    (luminance(current) + luminance(history_color) + 0.05);
  let flicker: f32 = select(0.0, mix(flickered, jump, FLICKER_RATE), is_valid);
  // Flicker on a still surface, which only the jitter can cause.
  let calm: f32 = saturate(flicker * FLICKER_GAIN) * still;
  let spread: vec3<f32> = sqrt(max(moment_squared / NEIGHBOURS - mean * mean, vec3<f32>(0.0))) * mix(0.5, 1.0, still) *
    mix(1.0, FLICKER_CLIP, calm) * mix(1.0, REACTIVE_CLIP, reactive);
  let previous: vec3<f32> = clipped(history_color, mean, mean - spread, mean + spread);
  // When upscaling, weight this frame by the nearest sample's distance from the pixel's centre in output pixels.
  let landed: vec2<f32> = (position - (nearest + 0.5 + jitter)) * upscale;
  let confidence: f32 = select(1.0, exp(dot(landed, landed) * WINDOW) * upscale * upscale, upscale > 1.001);
  let share: f32 = temporal.params.w * mix(1.0, FLICKER_WEIGHT, calm) * mix(1.0, REST_WEIGHT, resting);
  let resolved_weight: f32 = saturate(share * confidence + motion_share);
  let weight: f32 = select(1.0, mix(resolved_weight, max(resolved_weight, REACTIVE_WEIGHT), reactive), is_valid);

  let resolved: vec3<f32> = select(current, blended(current, previous, weight), is_valid);

  return TemporalTargets(vec4<f32>(resolved, select(0.0, distance, is_drawn)), flicker);
}
