#import "common/fullscreen"
#import "frame/fsr/common"

// `ffx_fsr3upscaler_prepare_reactivity.h`, at the drawn size: writes the reactive, disocclusion, shading change and
// accumulation masks, the accumulation the next frame starts from, and the thin features to lock. FSR scatters each
// lock to a display pixel; here the accumulation gathers them instead.
//
// The transparency and composition mask marks plants the wind moved this frame (`PLANT_COMPOSITION`). Swaying changes
// the coverage of an alpha-tested card, which its motion does not carry, so its locks must wear off and its history be
// clamped closer, as AMD advises for such surfaces. A still plant keeps its locks.

#import "common/gbuffer_flags"
@group(0) @binding(1) var dilated_depth: texture_2d<f32>;
@group(0) @binding(2) var dilated_motion: texture_2d<f32>;
// Reconstructed depth of the last frame, as the depth's bits per drawn texel.
@group(0) @binding(3) var<storage, read> reconstructed: array<u32>;
@group(0) @binding(4) var reactive_mask: texture_2d<f32>;
@group(0) @binding(5) var shading_change: texture_2d<f32>;
@group(0) @binding(6) var luma: texture_2d<f32>;
// Accumulation mask the last frame left for this one.
@group(0) @binding(7) var previous_accumulation: texture_2d<f32>;
@group(0) @binding(8) var linear_sampler: sampler;
// Material target of the G-buffer; its alpha holds the surface flags.
@group(0) @binding(9) var material_target: texture_2d<f32>;
// Dilated depth of the last frame.
@group(0) @binding(10) var previous_dilated_depth: texture_2d<f32>;

// `Ksep`: smallest depth separation a pixel can resolve, per unit of distance.
const DEPTH_SEPARATION: f32 = 1.37e-5;
// Largest luma difference between similar texels, as a share of the neighbourhood's range.
const SIMILAR_THRESHOLD: f32 = 0.9;
// Weakest thin feature that is locked.
const LOCK_STRENGTH_MIN: f32 = 1.0 / 100.0;
// Transparency and composition value of a plant the wind moved: its lock wears off within a few frames, and its history
// is clamped to about twice the neighbourhood's spread. At 1, which removes the lock and clamps tightest, a cut-out
// keeps almost no history at Performance, and plants flicker about twice as much as under DLSS.
const PLANT_COMPOSITION: f32 = 0.3;
// Difference in distance, as a share of it, within which the last frame's surface is still the same one.
const DISTANCE_TOLERANCE: f32 = 0.1;
// Texels that what is gone must have spanned in the last frame, both across and down. A line one texel wide spans up to
// five once dilated, and comes and goes with the jitter while it still stands.
const UNCOVERED_SPAN: i32 = 7;

struct PrepareReactivityOutput {
  @location(0) masks: vec4<f32>,
  @location(1) accumulation: vec4<f32>,
  @location(2) new_locks: vec4<f32>,
};

fn load_reconstructed(at: vec2<f32>) -> f32 {
  let texel: vec2<i32> = clamped_texel(at, fsr.render_size);

  return bitcast<f32>(reconstructed[u32(texel.y) * u32(fsr.render_size.x) + u32(texel.x)]);
}

// `ComputeDisocclusions`: returns how far the surface is behind what covered it in the last frame, relative to the
// depth separation the view can resolve at that distance.
fn disocclusion(uv: vec2<f32>, motion: vec2<f32>, view_depth: f32) -> f32 {
  let moved: vec2<f32> = motion * f32(to_4k_velocity(motion) > still_threshold(min(view_depth, FSR_FP16_MAX)));
  let footprint: BilinearFootprint = bilinear_footprint(uv + moved, fsr.render_size);
  let half_viewport: f32 = length(fsr.render_size * 0.5);
  var sum: f32 = 0.0;
  var weight_sum: f32 = 0.0;
  var is_potential: bool = true;

  for (var corner: i32 = 0; corner < 4 && is_potential; corner++) {
    let weight: f32 = footprint.weights[corner];

    if (weight > RECONSTRUCTED_DEPTH_WEIGHT_THRESHOLD) {
      let previous: f32 = to_view_depth(load_reconstructed(footprint.base + footprint_corner(corner)));
      let difference: f32 = view_depth - previous;

      is_potential = difference > FSR_FP32_MIN;

      if (is_potential) {
        let required: f32 = DEPTH_SEPARATION * half_viewport * max(view_depth, previous);

        sum += saturate(required / difference) * weight;
        weight_sum += weight;
      }
    }
  }

  return select(0.0, saturate(1.0 - sum / weight_sum), is_potential && weight_sum > 0.0);
}

// Returns the distance along the last frame's view of the surface at `uv` and a device depth.
fn previous_distance(uv: vec2<f32>, depth: f32) -> f32 {
  let distance: f32 = to_view_depth(depth);
  let across: vec2<f32> = (uv * vec2<f32>(2.0, -2.0) + vec2<f32>(-1.0, 1.0)) * fsr.device_to_view.zw * distance;

  return dot(fsr.previous_view_depth, vec4<f32>(across, -distance, 1.0));
}

// Returns the distance the last frame drew at a texel. A first-person place reads as nearer than the world, which it is
// drawn over, however far it reaches.
fn load_previous_distance(at: vec2<f32>) -> f32 {
  return to_view_depth(textureLoad(previous_dilated_depth, clamped_texel(at, fsr.render_size), 0).x);
}

// Returns whether what the last frame drew nearer than `limit` at a texel spans `UNCOVERED_SPAN` texels along `step`.
fn is_wide(at: vec2<f32>, step: vec2<f32>, limit: f32) -> bool {
  var span: i32 = 1;

  for (var side: f32 = -1.0; side < 2.0; side += 2.0) {
    for (var reach: i32 = 1; reach < UNCOVERED_SPAN; reach++) {
      let place: vec2<f32> = at + step * side * f32(reach);

      if (!is_on_screen(place, fsr.render_size) || load_previous_distance(place) >= limit) {
        break;
      }

      span++;
    }
  }

  return span >= UNCOVERED_SPAN;
}

// Returns one where the last frame drew something nearer than the surface that no longer stands around it, else zero.
//
// It is not in AMD's source, whose reconstructed depth holds only what this frame draws: an object removed from the
// scene, such as a weapon put away, leaves nothing there, so its colours would stay as a trusted history.
//
// The nearest surface of the 5x5 texels is compared, and only something wide counts as gone: wires, twigs and blades
// miss the samples of some frames, and would lose their history each time.
//
// Around a first-person place nothing is gone: it moves with the eye, by no motion of the view. Only the view's motion
// is known in depth, so a wide surface that recedes by a tenth of its distance in a frame loses its history too.
fn uncovered(position: vec2<f32>, uv: vec2<f32>, motion: vec2<f32>, depth: f32) -> f32 {
  let footprint: BilinearFootprint = bilinear_footprint(uv + motion, fsr.render_size);
  var farthest: f32 = 0.0;

  for (var corner: i32 = 0; corner < 4; corner++) {
    if (footprint.weights[corner] > RECONSTRUCTED_DEPTH_WEIGHT_THRESHOLD) {
      farthest = max(farthest, load_previous_distance(footprint.base + footprint_corner(corner)));
    }
  }

  if (farthest >= previous_distance(uv, depth) * (1.0 - DISTANCE_TOLERANCE)) {
    return 0.0;
  }

  var nearest: f32 = depth;

  for (var index: i32 = 1; index < 9; index++) {
    nearest = max(nearest, textureLoad(dilated_depth, clamped_texel(position + NEAREST_ORDER[index],
      fsr.render_size), 0).x);
  }

  if (nearest > fsr.first_person_depth) {
    return 0.0;
  }

  let limit: f32 = previous_distance(uv, nearest) * (1.0 - DISTANCE_TOLERANCE);
  let landed: vec2<f32> = floor((uv + motion) * fsr.render_size);

  return f32(farthest < limit && is_wide(landed, vec2<f32>(1.0, 0.0), limit)
    && is_wide(landed, vec2<f32>(0.0, 1.0), limit));
}

// `ComputeMotionDivergence`: returns how much slower the texel this motion lands on moves, weighted by how close the
// two depths are and by this texel's speed. A motion that leaves the screen lands on zeros, as a load outside a texture
// returns.
fn motion_divergence(uv: vec2<f32>, motion: vec2<f32>, depth: f32) -> f32 {
  let landing: vec2<f32> = trunc((uv + motion) * fsr.render_size);
  let is_landing_on_screen: bool = is_on_screen(landing, fsr.render_size);
  let texel: vec2<i32> = clamped_texel(landing, fsr.render_size);
  let landed_depth: f32 = select(0.0, textureLoad(dilated_depth, texel, 0).x, is_landing_on_screen);
  let landed_motion: vec2<f32> = select(vec2<f32>(0.0), textureLoad(dilated_motion, texel, 0).xy,
    is_landing_on_screen);
  let landed_velocity: f32 = to_4k_velocity(landed_motion);
  let velocity: f32 = to_4k_velocity(motion);
  let distance_factor: f32 = min_over_max(to_view_depth(landed_depth), to_view_depth(depth));
  // No divergence without motion: `saturate(0 / 0)` is zero on the hardware FSR targets.
  let slower: f32 = select(0.0, saturate(landed_velocity / velocity), velocity > 0.0);

  return (1.0 - slower) * distance_factor * saturate(velocity / 10.0);
}

// `DilateReactiveMasks`: returns the greatest reactivity of the 3x3 texels.
fn dilated_reactive(position: vec2<f32>) -> f32 {
  var reactive: f32 = 0.0;

  for (var index: i32 = 0; index < 9; index++) {
    reactive = max(reactive, textureLoad(reactive_mask, clamped_texel(position + NEAREST_ORDER[index],
      fsr.render_size), 0).x);
  }

  return reactive;
}

// `ComputeShadingChange`: returns the shading change, with back the jitter its pass removed.
fn shading_changed(uv: vec2<f32>) -> f32 {
  let shading_uv: vec2<f32> = clamped_uv(uv - fsr.jitter / fsr.render_size, fsr.shading_size);

  return saturate(textureSampleLevel(shading_change, linear_sampler, shading_uv, 0.0).x);
}

// `UpdateAccumulation`: returns the accumulation mask here, and the one the next frame starts from, a step more. It is
// the last frame's where there is a history and the surface was on the screen, lost to a shading change or a
// disocclusion.
fn update_accumulation(uv: vec2<f32>, motion: vec2<f32>, disoccluded: f32, changed: f32) -> vec2<f32> {
  let reprojected: vec2<f32> = uv + motion;
  var accumulation: f32 = 0.0;

  if (is_uv_inside(reprojected) && fsr.frame_index > 0.5) {
    accumulation = saturate(textureSampleLevel(previous_accumulation, linear_sampler,
      clamped_uv(reprojected, fsr.render_size), 0.0).x);
  }

  let scale: f32 = accumulation_scale();

  accumulation = mix(accumulation, 0.0, changed);
  accumulation = mix(accumulation, min(MIN_DISOCCLUSION_ACCUMULATION * scale, accumulation), disoccluded);
  accumulation *= f32(history_trust(vec4<f32>(0.0, disoccluded, changed, accumulation)) > 0.0);

  return vec2<f32>(accumulation, saturate(accumulation + ACCUMULATION_ADDED_PER_FRAME * scale));
}

// `ComputeThinFeatureConfidence`: returns the lock strength of a texel whose luma is above or below every dissimilar
// neighbour and that lies in no 2x2 quadrant of similar texels.
fn thin_feature(position: vec2<f32>) -> f32 {
  // AMD's order of the 3x3 texels: the centre, then row by row, `1 2 3 / 4 0 5 / 6 7 8`.
  let offsets: array<vec2<f32>, 9> = array<vec2<f32>, 9>(
    vec2<f32>(0.0, 0.0), vec2<f32>(-1.0, -1.0), vec2<f32>(0.0, -1.0), vec2<f32>(1.0, -1.0), vec2<f32>(-1.0, 0.0),
    vec2<f32>(1.0, 0.0), vec2<f32>(-1.0, 1.0), vec2<f32>(0.0, 1.0), vec2<f32>(1.0, 1.0),
  );
  var samples: array<f32, 9>;
  var least: f32 = FSR_FP32_MAX;
  var most: f32 = FSR_FP32_MIN;

  for (var index: i32 = 0; index < 9; index++) {
    samples[index] = textureLoad(luma, clamped_texel(position + offsets[index], fsr.render_size), 0).x;
    least = min(least, samples[index]);
    most = max(most, samples[index]);
  }

  let nucleus: f32 = samples[0];
  let range: f32 = most - least;
  var pattern: u32 = 1u;
  var dissimilar_min: f32 = FSR_FP32_MAX;
  var dissimilar_max: f32 = 0.0;

  for (var index: i32 = 1; index < 9; index++) {
    // `|s - n| / range < 0.9` without the division, which is NaN for a flat neighbourhood; there no neighbour is
    // similar.
    if (range > 0.0 && abs(samples[index] - nucleus) < SIMILAR_THRESHOLD * range) {
      pattern |= 1u << u32(index);
    } else {
      dissimilar_min = min(dissimilar_min, samples[index]);
      dissimilar_max = max(dissimilar_max, samples[index]);
    }
  }

  if (!(nucleus > dissimilar_max || nucleus < dissimilar_min)) {
    return 0.0;
  }

  // Bit patterns of the quadrants (upper left, upper right, lower left, lower right), each with the centre.
  let quadrants: vec4<u32> = vec4<u32>(0x17u, 0x2du, 0xd1u, 0x1a1u);

  for (var index: i32 = 0; index < 4; index++) {
    if ((pattern & quadrants[index]) == quadrants[index]) {
      return 0.0;
    }
  }

  return 1.0 - least / most;
}

// `DilateTransparencyAndCompositionMasks`: returns the mask value where the drawn texel is a plant the wind moved.
fn transparency_and_composition(texel: vec2<i32>) -> f32 {
  let flags: f32 = textureLoad(material_target, texel, 0).a;
  let is_moved_plant: bool = has_gbuffer_flag(flags, GBUFFER_FLAG_PLANT) && has_gbuffer_flag(flags, GBUFFER_FLAG_MOVED);

  return select(0.0, PLANT_COMPOSITION, is_moved_plant);
}

@fragment
fn fs_prepare_reactivity(in: FullscreenVarying) -> PrepareReactivityOutput {
  let position: vec2<f32> = floor(in.clip.xy);
  let texel: vec2<i32> = clamped_texel(position, fsr.render_size);
  let uv: vec2<f32> = (position + 0.5) / fsr.render_size;
  let motion: vec2<f32> = textureLoad(dilated_motion, texel, 0).xy;
  let depth: f32 = textureLoad(dilated_depth, texel, 0).x;
  let disoccluded: f32 = max(disocclusion(uv, motion, to_view_depth(depth)), uncovered(position, uv, motion, depth));
  let changed: f32 = max(dilated_reactive(position), shading_changed(uv));
  let accumulation: vec2<f32> = update_accumulation(uv, motion, disoccluded, changed);
  let lock: f32 = thin_feature(position);
  var out: PrepareReactivityOutput;

  out.masks = vec4<f32>(max(motion_divergence(uv, motion, depth), transparency_and_composition(texel)), disoccluded,
    changed, accumulation.x);
  out.accumulation = vec4<f32>(accumulation.y, 0.0, 0.0, 1.0);
  out.new_locks = vec4<f32>(select(0.0, lock, lock > LOCK_STRENGTH_MIN), 0.0, 0.0, 1.0);

  return out;
}
