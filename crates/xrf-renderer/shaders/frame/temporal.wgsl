#import "common/camera"
#import "common/fullscreen"
#import "common/luminance"
#import "common/reactive"

// The temporal resolve, after Karis's "High Quality Temporal Supersampling": this frame's jittered samples blended
// with the history the camera's motion carries to each pixel, the history clipped to the colours around it, upscaling
// as TAAU where the frame is drawn smaller than the history. Motion is each surface's own, from the motion target, and
// the camera's from depth where nothing was drawn. Where the water, a translucent surface or a particle changed the
// frame, whose motion and depth are what lies behind them, the history counts for less and is clipped tighter, as
// FSR's reactive mask weighs it.

// This frame as drawn, its depth, the history (colour, then distance along the view, zero where nothing was drawn)
// and its sampler, what moves the history onto this frame, and how far each surface's point moved since the last frame,
// as the G-buffer wrote it.
#import "generated/frame/temporal"

// Share of a point's distance its history's may differ by and still be taken as the same surface.
const DISTANCE_TOLERANCE: f32 = 0.1;
// Output pixels of motion at which the history counts for nothing more than the neighbourhood lets it.
const MAX_MOTION: f32 = 128.0;
// `exp(-2.29 x²)`'s factor: Karis's fit of a Blackman-Harris window a pixel wide.
const WINDOW: f32 = -2.29;
const NEIGHBOURS: f32 = 9.0;
// The share of this frame a fully reactive pixel takes at least, and how far its history's clip box narrows.
const REACTIVE_WEIGHT: f32 = 0.5;
const REACTIVE_CLIP: f32 = 0.5;
// How fast a pixel's flicker, its frame's jump against its history relative to their brightness, follows; how much
// flicker counts as all of it; and how far a pixel flickering in place widens its clip box and narrows this frame's
// share, so the history settles where the jittered samples swing (a swaying blade's edge) rather than following them.
const FLICKER_RATE: f32 = 0.2;
const FLICKER_GAIN: f32 = 8.0;
const FLICKER_CLIP: f32 = 3.0;
const FLICKER_WEIGHT: f32 = 0.25;

// How far what was drawn over the opaque frame changed a drawn texel, from none to one.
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

// The world point a drawn texel shows at a depth.
fn world_at(texel: vec2<f32>, depth: f32) -> vec3<f32> {
  let rotation: mat3x3<f32> = transpose(mat3x3<f32>(camera.view[0].xyz, camera.view[1].xyz, camera.view[2].xyz));

  return rotation * camera_view_position(texel + 0.5, depth) + camera.position.xyz;
}

// Where a world point falls on the screen through a view projection, as a texture coordinate.
fn to_uv(view_projection: mat4x4<f32>, world: vec3<f32>) -> vec2<f32> {
  let clip: vec4<f32> = view_projection * vec4<f32>(world, 1.0);
  let ndc: vec2<f32> = clip.xy / clip.w;

  return vec2<f32>(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
}

// The history clipped towards the neighbourhood's mean onto the box of its colours (Playdead's `clip_aabb`), so a
// colour the neighbourhood no longer has fades out rather than trails.
fn clipped(color: vec3<f32>, mean: vec3<f32>, minimum: vec3<f32>, maximum: vec3<f32>) -> vec3<f32> {
  let center: vec3<f32> = clamp(mean, minimum, maximum);
  let extent: vec3<f32> = (maximum - minimum) * 0.5 + 1e-7;
  let offset: vec3<f32> = color - center;
  let units: vec3<f32> = abs(offset / extent);
  let reach: f32 = max(units.x, max(units.y, units.z));

  return select(color, center + offset / reach, reach > 1.0);
}

// The history at a point, Catmull-Rom filtered in five bilinear fetches: a bilinear one blurs a moving view a little
// more every frame it is resampled.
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

// The resolved frame, which is the next history, and how much the pixel flickers.
struct TemporalTargets {
  @location(0) resolved: vec4<f32>,
  @location(1) flicker: f32,
};

// This frame and the history blended, each weighed down by its brightness so a bright sample does not flicker.
fn blended(current: vec3<f32>, previous: vec3<f32>, weight: f32) -> vec3<f32> {
  let current_weight: f32 = weight / (luminance(current) + 1.0);
  let previous_weight: f32 = (1.0 - weight) / (luminance(previous) + 1.0);

  return (current * current_weight + previous * previous_weight) / max(current_weight + previous_weight, 1e-5);
}

@fragment
fn fs_temporal(in: FullscreenVarying) -> TemporalTargets {
  let input_size: vec2<f32> = vec2<f32>(textureDimensions(frame));
  let output_size: vec2<f32> = vec2<f32>(textureDimensions(history));
  // Output pixels a drawn one spans across; one unscaled.
  let upscale: f32 = output_size.x / input_size.x;
  let jitter: vec2<f32> = temporal.params.xy;
  let uv: vec2<f32> = in.clip.xy / output_size;
  let position: vec2<f32> = uv * input_size;
  // The drawn texel whose jittered sample lies nearest this pixel's centre.
  let nearest: vec2<f32> = floor(position - jitter);

  // The nearest surface around it, whose motion carries an edge's history with the edge rather than its background.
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

  // The surface is told by the nearest of the texels around, as its motion is: the nearest texel alone flips between a
  // blade and what is behind it as the jitter turns, and the history would be thrown away at every thin edge.
  let is_drawn: bool = closest_depth > 0.0;
  let distance: f32 = -camera_view_position(closest + 0.5, closest_depth).z;
  let moving: vec3<f32> = world_at(closest, closest_depth);
  let surface_motion: vec2<f32> = textureLoad(motion_target, vec2<i32>(clamp(closest, vec2<f32>(0.0),
    input_size - 1.0)), 0).xy;
  let moved: vec2<f32> = select(to_uv(temporal.current, moving) - to_uv(temporal.previous, moving), surface_motion,
    closest_depth > 0.0);
  let before: vec2<f32> = uv - moved;

  // The history stands for this surface where it showed something as far from the camera as this point was then.
  let is_inside: bool = all(before >= vec2<f32>(0.0)) && all(before <= vec2<f32>(1.0));
  let history_texel: vec2<i32> = vec2<i32>(clamp(floor(before * output_size), vec2<f32>(0.0), output_size - 1.0));
  let history_distance: f32 = textureLoad(history, history_texel, 0).a;
  let expected: f32 = -(temporal.previous_view * vec4<f32>(moving, 1.0)).z;
  let is_same_surface: bool = select(history_distance <= 0.0,
    abs(history_distance - expected) <= expected * DISTANCE_TOLERANCE, is_drawn);
  // A history that is not a number would keep its pixel for ever, so it stands only where it is one. Kept at the last
  // frame's pre-exposure, it is brought to this one's, so an adapting exposure does not lag behind the light.
  let history_color: vec3<f32> = catmull_rom(before, output_size) * temporal.exposure.x;
  let is_valid: bool = temporal.params.z > 0.5 && is_inside && is_same_surface && all(history_color == history_color);

  // This frame's colour where the pixel's centre is, and the spread of colours around it.
  var sum: vec3<f32> = vec3<f32>(0.0);
  var weights: f32 = 0.0;
  var moment: vec3<f32> = vec3<f32>(0.0);
  var moment_squared: vec3<f32> = vec3<f32>(0.0);

  for (var index: i32 = 0; index < 9; index++) {
    let at: vec2<f32> = nearest + vec2<f32>(f32(index % 3 - 1), f32(index / 3 - 1));
    let color: vec3<f32> = load_frame(at, input_size);
    let offset: vec2<f32> = position - (at + 0.5 + jitter);
    let weight: f32 = exp(dot(offset, offset) * WINDOW);

    sum += color * weight;
    weights += weight;
    moment += color;
    moment_squared += color * color;
  }

  let current: vec3<f32> = sum / max(weights, 1e-5);
  let mean: vec3<f32> = moment / NEIGHBOURS;
  let motion_share: f32 = saturate(length(moved * output_size) / MAX_MOTION);
  // Wider while still, so a sub-pixel edge keeps its history; tighter while moving, so nothing trails.
  let still: f32 = (1.0 - motion_share) * (1.0 - motion_share);
  let reactive: f32 = reactive_at(nearest, input_size);
  // How much the pixel flickers: its frame's jump against the history this frame, folded into the last frame's.
  let jump: f32 = abs(luminance(current) - luminance(history_color)) /
    (luminance(current) + luminance(history_color) + 0.05);
  let flicker: f32 = select(0.0, mix(textureLoad(flicker_history, history_texel, 0).r, jump, FLICKER_RATE), is_valid);
  // Flickering where its surface stands still, which only the samples' swing changes.
  let calm: f32 = saturate(flicker * FLICKER_GAIN) * still;
  let spread: vec3<f32> = sqrt(max(moment_squared / NEIGHBOURS - mean * mean, vec3<f32>(0.0))) * mix(0.5, 1.0, still) *
    mix(1.0, FLICKER_CLIP, calm) * mix(1.0, REACTIVE_CLIP, reactive);
  let previous: vec3<f32> = clipped(history_color, mean, mean - spread, mean + spread);
  // The nearest sample's distance from this pixel's centre, in output pixels, weighs this frame; unscaled, as is.
  let landed: vec2<f32> = (position - (nearest + 0.5 + jitter)) * upscale;
  let confidence: f32 = select(1.0, exp(dot(landed, landed) * WINDOW) * upscale * upscale, upscale > 1.001);
  let resolved_weight: f32 = saturate(temporal.params.w * mix(1.0, FLICKER_WEIGHT, calm) * confidence + motion_share);
  let weight: f32 = select(1.0, mix(resolved_weight, max(resolved_weight, REACTIVE_WEIGHT), reactive), is_valid);

  let resolved: vec3<f32> = select(current, blended(current, previous, weight), is_valid);

  return TemporalTargets(vec4<f32>(resolved, select(0.0, distance, is_drawn)), flicker);
}
