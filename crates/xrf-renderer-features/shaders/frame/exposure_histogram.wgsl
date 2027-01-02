#import "common/luminance"
#import "common/lighting"
#import "common/display_transform"

// Exposure of linear lighting, in two passes. `cs_bin` counts every fourth texel each way into a histogram of log2
// luminance, with the centre weighted up to four times the edges and the sky left out. `cs_settle` averages the
// histogram between its dark and bright cutoffs and sets the scale from it.
//
// The average is shown at a daylit exterior's level, plus a kept share of its distance from the reference, and never
// below the dark limit. The scale moves a limited number of stops per second, faster when darkening, eases in near the
// target, and holds while lightning lights the frame. At the authored levels the average meter and its step are used
// instead (`ExposureHistogramUniform::is_average_metered`), which see the sky too.

#import "generated/frame/exposure_histogram"

// Luminance bins (`ExposureHistogramUniform::BINS`).
const BINS: u32 = 128u;
// Texels between samples along each axis.
const SAMPLE_STRIDE: u32 = 4u;
// Side of a counting workgroup (`ExposurePass::HISTOGRAM_WORKGROUP`).
const HISTOGRAM_WORKGROUP: u32 = 16u;
// Percentile of the land's luminance taken as its bright end (`ExposureHistogramUniform::BRIGHT_SHARE`), such as
// moonlit metal at night.
const BRIGHT_SHARE: f32 = 0.99;
// Slots of the average meter's sum and count, after the histogram's bins (`ExposureHistogramUniform::AVERAGE_SLOTS`).
// The sum is in steps of 1/64, and each workgroup adds once, so a frame 8,000 texels across still fits the slot.
const AVERAGE_SUM: u32 = 128u;
const AVERAGE_COUNT: u32 = 129u;
const AVERAGE_STEPS: f32 = 64.0;
// Bounds of the average meter's scale.
const AVERAGE_LEAST_SCALE: f32 = 1.0 / 128.0;
const AVERAGE_MOST_SCALE: f32 = 20.0;
// Invocations of a counting workgroup.
const HISTOGRAM_INVOCATIONS: u32 = HISTOGRAM_WORKGROUP * HISTOGRAM_WORKGROUP;

var<workgroup> local_bins: array<atomic<u32>, 128>;
var<workgroup> counts: array<u32, 128>;
var<workgroup> local_average: array<f32, 256>;
var<workgroup> local_average_count: atomic<u32>;

// Takes the average meter's exposure step at the authored levels from the metered mean `luminance`. The step runs on
// the scale this frame is shown at in display values, the authored scale times the light's unit without the
// compensation, encoded for the display, and is converted back after.
fn average_scale(luminance: f32) -> f32 {
  let unit: f32 = light_unit(lighting) / params.compensation_scale;
  let current: f32 = pow(max(unit * state.adapted, 1e-12), 1.0 / SRGB_DISPLAY_POWER);
  let wanted: f32 = params.average_target / (luminance * params.average_weight + params.average_floor);
  var next: f32 = mix(current, wanted, params.average_blend);

  if (params.snap > 0.5) {
    next = average_settled_scale(
      luminance, current, params.average_target, params.average_weight, params.average_floor,
    );
  }

  next = clamp(next, AVERAGE_LEAST_SCALE, AVERAGE_MOST_SCALE);

  return pow(next, SRGB_DISPLAY_POWER) / unit;
}

// Returns the sky `shown` at `share` of the frame's exposure as it would be shown at the whole of it: taken back
// through the curve it is drawn with (`sky_picture_shown` in `common/sky_clouds`), which bends too much for a plain
// division.
fn sky_shown_whole(shown: vec3<f32>, share: f32) -> vec3<f32> {
  return srgb_encoded(tonemap(untonemapped(srgb_decoded(shown), share), 1.0));
}

@compute @workgroup_size(16, 16)
fn cs_bin(@builtin(global_invocation_id) id: vec3<u32>, @builtin(local_invocation_index) index: u32) {
  if (index < BINS) {
    atomicStore(&local_bins[index], 0u);
  }

  if (index == 0u) {
    atomicStore(&local_average_count, 0u);
  }

  local_average[index] = 0.0;
  workgroupBarrier();

  let size: vec2<u32> = textureDimensions(scene);
  let texel: vec2<u32> = id.xy * SAMPLE_STRIDE;
  let is_average_metered: bool = params.is_average_metered > 0.5;

  if (all(texel < size)) {
    // The scene holds light at this frame's scale.
    let colour: vec3<f32> = textureLoad(scene, texel, 0).rgb;
    let held: f32 = luminance(colour);
    let light: f32 = held / max(state.adapted, 1e-6);
    let at: f32 = saturate((log2(max(light, 1e-9)) - params.least_log) / params.span_log);
    let bin: u32 = min(u32(at * f32(BINS)), BINS - 1u);
    let off_centre: f32 = length((vec2<f32>(texel) + 0.5) / vec2<f32>(size) - 0.5) * 2.0;
    // The histogram counts the land alone. The weather's sky and sun are pictures with no level relative to the ground,
    // so seeing them must not darken it, and a frame of sky alone keeps its exposure.
    let is_sky: bool = textureLoad(depth_target, min(texel, textureDimensions(depth_target) - 1u), 0) <= 0.0;
    let weight: u32 = select(1u + u32(3.0 * saturate(1.0 - off_centre)), 0u, is_sky);

    atomicAdd(&local_bins[bin], weight);

    // The average meter counts the sky too: the exposed colour of the land, and the sky as the display would show it at
    // the whole exposure, so the share the sky takes leaves the land's exposure alone.
    if (is_average_metered) {
      var shown: vec3<f32> = srgb_encoded(colour);

      if (is_sky) {
        shown = sky_shown_whole(shown_for_display(colour, lighting.display), picture_share(lighting));
      }

      local_average[index] = average_metered_shown(shown);
      atomicAdd(&local_average_count, 1u);
    }
  }

  workgroupBarrier();

  if (index < BINS) {
    atomicAdd(&bins[index], atomicLoad(&local_bins[index]));
  }

  if (!is_average_metered) {
    return;
  }

  // Sum the workgroup's readings by halves before rounding, so readings below one step still count.
  for (var stride: u32 = HISTOGRAM_INVOCATIONS / 2u; stride > 0u; stride /= 2u) {
    if (index < stride) {
      local_average[index] += local_average[index + stride];
    }

    workgroupBarrier();
  }

  if (index == 0u) {
    atomicAdd(&bins[AVERAGE_SUM], u32(round(local_average[0] * AVERAGE_STEPS)));
    atomicAdd(&bins[AVERAGE_COUNT], atomicLoad(&local_average_count));
  }
}

@compute @workgroup_size(128)
fn cs_settle(@builtin(local_invocation_index) index: u32) {
  counts[index] = atomicLoad(&bins[index]);
  // Each frame meters afresh, so empty the bin for the next one.
  atomicStore(&bins[index], 0u);
  workgroupBarrier();

  if (index != 0u) {
    return;
  }

  let average_sum: u32 = atomicLoad(&bins[AVERAGE_SUM]);
  let average_count: u32 = atomicLoad(&bins[AVERAGE_COUNT]);

  atomicStore(&bins[AVERAGE_SUM], 0u);
  atomicStore(&bins[AVERAGE_COUNT], 0u);

  var total: f32 = 0.0;

  for (var bin: u32 = 0u; bin < BINS; bin++) {
    total += f32(counts[bin]);
  }

  // Scale this frame's tonemap used, kept also when a frame of sky alone holds its exposure.
  state.used = state.adapted;

  // The average meter's scale also moves for a frame of sky alone.
  let is_average_metered: bool = params.is_average_metered > 0.5;

  if (is_average_metered && average_count > 0u) {
    state.adapted = average_scale(f32(average_sum) / (f32(average_count) * AVERAGE_STEPS));
  }

  if (total <= 0.0) {
    return;
  }

  let low: f32 = total * params.low_share;
  let high: f32 = total * params.high_share;
  var below: f32 = 0.0;
  var weight: f32 = 0.0;
  var sum: f32 = 0.0;
  let brightest: f32 = total * BRIGHT_SHARE;
  var bright: f32 = params.least_log;

  // Weigh each bin's count inside the window by its middle log2 luminance, and find the bin of the bright end.
  for (var bin: u32 = 0u; bin < BINS; bin++) {
    let count: f32 = f32(counts[bin]);
    let windowed: f32 = max(min(below + count, high) - max(below, low), 0.0);
    let middle: f32 = params.least_log + (f32(bin) + 0.5) / f32(BINS) * params.span_log;

    // Interpolate within the bin, so the bright end moves smoothly.
    if (below < brightest && below + count >= brightest) {
      bright = params.least_log + (f32(bin) + (brightest - below) / max(count, 1.0)) / f32(BINS) * params.span_log;
    }

    below += count;
    weight += windowed;
    sum += windowed * middle;
  }

  let average: f32 = select(log2(params.aim), sum / max(weight, 1e-6), weight > 0.0);

  // The key and the bright end at the average meter's new scale.
  if (is_average_metered) {
    let scale: f32 = log2(max(state.adapted, 1e-12));

    state.key = average + scale;
    state.bright = bright + scale;

    return;
  }

  let shown: f32 = max(log2(params.aim) + params.kept_share * (average - params.reference_log), params.darkest_log);
  let wanted: f32 = clamp(shown - average, params.least_scale_log, params.most_scale_log);
  let current: f32 = log2(max(state.adapted, 1e-6));
  let gap: f32 = wanted - current;
  let rate: f32 = select(params.brightening, params.darkening, wanted < current);
  let reach: f32 = rate * params.delta;
  // Take the smaller of the linear step at the full rate and the eased step within the easing stops, so the speed is
  // continuous where they meet.
  let linear: f32 = clamp(gap, -reach, reach);
  let eased: f32 = gap * (1.0 - exp(-reach / params.easing_stops));
  let moved: f32 = select(linear, eased, abs(eased) < abs(linear));
  let next: f32 = select(current + moved, wanted, params.snap > 0.5);

  state.adapted = exp2(next);
  // The key and the bright end at the new scale.
  state.key = average + next;
  state.bright = bright + next;
}
