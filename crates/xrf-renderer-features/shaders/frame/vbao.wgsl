#import "common/camera"
#import "common/scene_light"
#import "common/octahedral"
#import "common/fullscreen"
#import "common/visibility_bitmask"

// Ambient occlusion by visibility bitmask (VBAO) at half the frame's size. Slices around the view are searched into a
// bitmask (`common/visibility_bitmask`) where each sample is an occluder `thickness` deep, so light passes behind
// grass, fences and branches. The result is accumulated over frames by the motion target and filtered. Red holds the
// visibility, green the distance along the view, zero where nothing is drawn, and blue, in the accumulation, its frame
// count.
//
// When lit, the same search gathers indirect light: each sample adds the light its surface leaves (`fs_light_source`),
// weighted by the bits it newly sets, which are its share of the directions over the point, and by how far it faces the
// point. The filtered light keeps the distance along the view in alpha.

// The normals, depth and motion, the settings, the earlier stage's result and the last accumulation; when lit, also the
// albedo, material and light, the light source at the search's size, and the earlier stage's and last frame's light.
#import "generated/frame/vbao"
#import "common/math"
#import "common/luminance"

// Share of the radius past which samples are dropped by noise, more of them farther out.
const FALLOFF_START: f32 = 0.6;
// Power applied to the even spread of steps along a slice, which crowds them towards the point.
const STEP_POWER: f32 = 1.6;
// Radius in search pixels, above 1, over which the occlusion fades in; below 1 nothing is searched.
const FADE_PIXELS: f32 = 3.0;
// Difference in distance, as a share of it, within which the last frame's result is reused.
const HISTORY_TOLERANCE: f32 = 0.08;
// Margin by which the reused visibility may leave the range of this frame's search around the pixel.
const HISTORY_MARGIN: f32 = 0.15;
// Margin by which the reused light may leave the range of this frame's search around the pixel, as a share of the
// brightest channel there.
const LIGHT_HISTORY_MARGIN: f32 = 0.25;
// Distance off the plane through the point, as a share of its distance, at which a neighbour leaves the filter.
const FILTER_TOLERANCE: f32 = 0.04;
// Fraction of the golden ratio, which spreads the steps' noise.
const GOLDEN: f32 = 0.618034;
// Most luminance a surface leaves, so a lamp's hot spot does not flare what it bounces onto.
const SOURCE_LIMIT: f32 = 4.0;
// Cosine towards the point from which a sample's whole light counts. A diffuse surface's light leaves it alike in all
// directions, so only back faces and edge-on ones are dropped.
const FACING_FADE: f32 = 0.2;

struct SearchPoint {
  depth: f32,
  position: vec3<f32>,
  // Search pixel of the point.
  pixel: vec2<f32>,
};

// View ray of a search pixel at a view depth of 1, and its change per pixel along each axis. A perspective's rays
// change evenly across the viewport, so any pixel's ray is a sum of these, and its point is the ray times its depth.
struct SearchRays {
  origin: vec3<f32>,
  along_x: vec3<f32>,
  along_y: vec3<f32>,
};

// Returns the view ray through a search pixel's even texel at a view depth of 1. For an orthographic view it is the
// position across the view, whose depth the caller sets.
fn search_ray(pixel: vec2<f32>) -> vec3<f32> {
  let point: vec3<f32> = camera_view_position(pixel * 2.0 + 0.5, 1.0);

  if (camera_is_orthographic()) {
    return vec3<f32>(point.xy, -1.0);
  }

  return point / -point.z;
}

fn search_rays(pixel: vec2<f32>) -> SearchRays {
  let origin: vec3<f32> = search_ray(pixel);

  return SearchRays(
    origin,
    search_ray(pixel + vec2<f32>(1.0, 0.0)) - origin,
    search_ray(pixel + vec2<f32>(0.0, 1.0)) - origin,
  );
}

// Writes the view depth of each search pixel, the even texel of its 2x2, or zero where nothing is drawn, so a sample
// reads four bytes and needs no unprojection.
@fragment
fn fs_points(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let texel: vec2<i32> = min(vec2<i32>(floor(in.clip.xy) * 2.0), vec2<i32>(textureDimensions(depth_target)) - 1);
  let depth: f32 = textureLoad(depth_target, texel, 0);

  return vec4<f32>(select(0.0, camera_view_position(vec2<f32>(texel) + 0.5, depth).z, depth > 0.0), 0.0, 0.0, 0.0);
}

// Returns the point at a search pixel from its view depth along its ray, with a `depth` of 0 where nothing is drawn.
fn search_point(rays: SearchRays, origin: vec2<f32>, at: vec2<f32>, last: vec2<f32>) -> SearchPoint {
  let pixel: vec2<f32> = clamp(at, vec2<f32>(0.0), last);
  let depth: f32 = textureLoad(points, vec2<i32>(pixel), 0).x;
  let along: vec2<f32> = pixel - origin;
  let ray: vec3<f32> = rays.origin + rays.along_x * along.x + rays.along_y * along.y;

  let place: vec3<f32> = select(ray * -depth, vec3<f32>(ray.xy, depth), camera_is_orthographic());

  return SearchPoint(select(0.0, 1.0, depth < 0.0), place, pixel);
}

// Returns the view space normal at a search pixel's even texel.
fn point_normal(pixel: vec2<i32>) -> vec3<f32> {
  return octahedral_decode(textureLoad(normal_target, pixel * 2, 0).xy);
}

// Returns Bayer's 4x4 ordered dither, from 0 to 15/16, with each value once per tile and neighbours far apart.
fn bayer(pixel: vec2<u32>) -> f32 {
  let y: u32 = pixel.y & 3u;
  let mixed: u32 = (pixel.x & 3u) ^ y;

  return f32(((mixed & 1u) << 3u) | ((y & 1u) << 2u) | (mixed & 2u) | ((y & 2u) >> 1u)) / 16.0;
}

// Writes the light the frame's surfaces leave, at the search's size: the albedo times the light on it, limited to
// `SOURCE_LIMIT`. Self-lit surfaces leave none, since the lamps already account for their light.
@fragment
fn fs_light_source(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let texel: vec2<i32> = min(vec2<i32>(floor(in.clip.xy) * 2.0), vec2<i32>(textureDimensions(depth_target)) - 1);

  if (textureLoad(depth_target, texel, 0) <= 0.0) {
    return vec4<f32>(0.0);
  }

  if (has_gbuffer_flag(textureLoad(material_target, texel, 0).a, GBUFFER_FLAG_EMISSIVE)) {
    return vec4<f32>(0.0);
  }

  let light: vec3<f32> = authored_colour(textureLoad(albedo_target, texel, 0).rgb) *
    textureLoad(light_target, texel, 0).rgb;
  return vec4<f32>(light * min(1.0, SOURCE_LIMIT / max(luminance(light), 1e-4)), 1.0);
}

// Result of a search: the occlusion, and the gathered light when lit.
struct Searched {
  occlusion: vec4<f32>,
  light: vec4<f32>,
};

// Searches at a pixel, gathering light through each sample's newly set bits when `is_lit`.
fn search(clip: vec2<f32>, is_lit: bool) -> Searched {
  let frame: vec2<f32> = vec2<f32>(textureDimensions(depth_target));
  let last: vec2<f32> = floor((frame - 1.0) / 2.0);
  let pixel: vec2<f32> = floor(clip);
  let rays: SearchRays = search_rays(pixel);
  let center: SearchPoint = search_point(rays, pixel, pixel, last);
  let dark: vec4<f32> = vec4<f32>(0.0, 0.0, 0.0, 1.0);

  if (center.depth <= 0.0) {
    return Searched(vec4<f32>(1.0, 0.0, 0.0, 1.0), dark);
  }

  let position: vec3<f32> = center.position;
  let distance: f32 = -position.z;
  let normal: vec3<f32> = point_normal(vec2<i32>(pixel));
  let to_camera: vec3<f32> = -camera_view_ray(position);
  // Metres per search pixel: by the distance in a perspective, constant in an orthographic view.
  let pixel_metres: f32 = select(distance * occlusion.spread, occlusion.spread, camera_is_orthographic());
  let screen_radius: f32 = min(occlusion.radius / pixel_metres, occlusion.reach);

  // A radius under a pixel leaves nothing to search.
  if (screen_radius < 1.0) {
    return Searched(vec4<f32>(1.0, distance, 0.0, 1.0), dark);
  }

  let tile: vec2<u32> = vec2<u32>(pixel);
  let slice_noise: f32 = fract(bayer(tile) + 0.5 / 16.0 + occlusion.slice_noise);
  let step_noise: f32 = fract(bayer(tile.yx + vec2<u32>(1u, 2u)) + occlusion.step_noise);
  var visible: f32 = 0.0;
  var light: vec3<f32> = vec3<f32>(0.0);
  var weights: f32 = 0.0;

  // Light reaches farther than the occlusion. The steps past the occlusion's radius gather light alone, so the
  // occlusion's samples are the same lit or not.
  let light_radius: f32 = min(occlusion.light_radius / pixel_metres, occlusion.reach);
  let far_steps: u32 = select(0u, occlusion.light_steps, is_lit && light_radius > screen_radius + 1.0);

  for (var slice: u32 = 0u; slice < occlusion.slices; slice++) {
    let phi: f32 = (f32(slice) + slice_noise) / f32(occlusion.slices) * PI;
    // The target's `y` grows down and the view's grows up.
    let along_screen: vec2<f32> = vec2<f32>(cos(phi), -sin(phi));
    let frame_slice: BitmaskSlice = bitmask_slice(normal, to_camera, vec3<f32>(cos(phi), sin(phi), 0.0));
    var mask: u32 = 0u;
    // Mask for the light, set by every sample within the light's radius.
    var light_mask: u32 = 0u;
    var slice_light: vec3<f32> = vec3<f32>(0.0);

    for (var step: u32 = 0u; step < occlusion.steps + far_steps; step++) {
      let jitter: f32 = fract(step_noise + f32(step + slice * occlusion.steps) * GOLDEN);
      let is_near: bool = step < occlusion.steps;
      let near: f32 = pow((f32(step) + jitter) / f32(occlusion.steps), STEP_POWER) * screen_radius;
      let far: f32 = mix(screen_radius, light_radius, (f32(step - min(step, occlusion.steps)) + jitter) / f32(max(far_steps, 1u)));
      let reach: f32 = max(select(far, near, is_near), 1.0);
      let offset: vec2<f32> = round(along_screen * reach);
      // Share of the radius at which this step's samples are dropped.
      let spread: f32 = mix(FALLOFF_START, 1.0, fract(jitter + 0.5 + slice_noise));
      let falloff: f32 = select(0.0, occlusion.radius * spread, is_near);
      let light_falloff: f32 = select(falloff, occlusion.light_radius * spread, is_lit);

      for (var side: i32 = -1; side <= 1; side += 2) {
        let sample: SearchPoint = search_point(rays, pixel, pixel + offset * f32(side), last);
        let front: vec3<f32> = sample.position - position;
        let reach_metres: f32 = length(front);

        // Skip a sample with nothing drawn or past the radius.
        if (sample.depth <= 0.0 || reach_metres < 1e-4 || reach_metres > max(falloff, light_falloff)) {
          continue;
        }

        let back: vec3<f32> = front + normalize(sample.position) * occlusion.thickness;
        let bits: u32 = bitmask_occluder(frame_slice, to_camera, front, back, f32(side));

        if (reach_metres <= falloff) {
          mask |= bits;
        }

        if (!is_lit || reach_metres > light_falloff) {
          continue;
        }

        // Bits that nothing nearer has set: the share of the slice the sample is seen through.
        let fresh: u32 = bits & ~light_mask;

        light_mask |= bits;

        if (fresh != 0u) {
          let at: vec2<i32> = vec2<i32>(sample.pixel);
          let leaving: vec3<f32> = textureLoad(light_source, at, 0).rgb;
          let facing: f32 = dot(point_normal(at), -front / reach_metres);

          slice_light += leaving * (f32(countOneBits(fresh)) * smoothstep(0.0, FACING_FADE, facing));
        }
      }
    }

    visible += frame_slice.weight * bitmask_visibility(mask);
    light += frame_slice.weight * slice_light / f32(BITMASK_BITS);
    weights += frame_slice.weight;
  }

  let has_weight: bool = weights > 1e-4;
  let visibility: f32 = select(1.0, visible / weights, has_weight);
  let fade: f32 = saturate((screen_radius - 1.0) / FADE_PIXELS);
  let gathered: vec3<f32> = select(vec3<f32>(0.0), light / weights, has_weight);

  return Searched(vec4<f32>(mix(1.0, visibility, fade), distance, 0.0, 1.0), vec4<f32>(gathered * fade, 1.0));
}

@fragment
fn fs_search(in: FullscreenVarying) -> @location(0) vec4<f32> {
  return search(in.clip.xy, false).occlusion;
}

// The occlusion and the gathered light as two targets.
struct SearchedTargets {
  @location(0) occlusion: vec4<f32>,
  @location(1) light: vec4<f32>,
};

@fragment
fn fs_search_lit(in: FullscreenVarying) -> SearchedTargets {
  let searched: Searched = search(in.clip.xy, true);

  return SearchedTargets(searched.occlusion, searched.light);
}

// Blends this frame's search with the last accumulation, reprojected by the motion target and read bilinearly where it
// held the same surface: a running average over at most `frames` frames. It is kept near the range the search finds
// around the pixel, so a moved occluder or light does not trail. When `is_lit`, the light is blended by the same
// weights.
fn accumulate(clip: vec2<f32>, is_lit: bool) -> Searched {
  let pixel: vec2<f32> = floor(clip);
  let size: vec2<f32> = vec2<f32>(textureDimensions(source));
  let searched: vec2<f32> = textureLoad(source, vec2<i32>(pixel), 0).xy;
  let fresh: vec4<f32> = vec4<f32>(searched, 1.0, 1.0);
  var fresh_light: vec4<f32> = vec4<f32>(0.0, 0.0, 0.0, 1.0);

  if (is_lit) {
    fresh_light = vec4<f32>(textureLoad(gathered, vec2<i32>(pixel), 0).rgb, 1.0);
  }

  if (searched.y <= 0.0) {
    return Searched(vec4<f32>(1.0, 0.0, 0.0, 1.0), vec4<f32>(0.0, 0.0, 0.0, 1.0));
  }

  if (occlusion.has_history < 0.5) {
    return Searched(fresh, fresh_light);
  }

  let frame: vec2<f32> = vec2<f32>(textureDimensions(depth_target));
  let texel: vec2<f32> = min(pixel * 2.0, frame - 1.0);
  let depth: f32 = textureLoad(depth_target, vec2<i32>(texel), 0);
  let uv: vec2<f32> = (texel + 0.5) / frame;
  let world: vec3<f32> = camera_unproject(vec2<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0), depth);
  // Distance of this point along the last frame's view.
  let expected: f32 = (camera.motion_previous * vec4<f32>(world, 1.0)).w;
  let before: vec2<f32> = uv - textureLoad(motion_target, vec2<i32>(texel), 0).xy;

  if (any(before < vec2<f32>(0.0)) || any(before > vec2<f32>(1.0))) {
    return Searched(fresh, fresh_light);
  }

  let at: vec2<f32> = before * size - 0.5;
  let base: vec2<f32> = floor(at);
  let fraction: vec2<f32> = at - base;
  var carried: vec2<f32> = vec2<f32>(0.0);
  var carried_light: vec3<f32> = vec3<f32>(0.0);
  var weights: f32 = 0.0;

  for (var corner: u32 = 0u; corner < 4u; corner++) {
    let offset: vec2<f32> = vec2<f32>(f32(corner & 1u), f32(corner >> 1u));
    let held_at: vec2<i32> = vec2<i32>(clamp(base + offset, vec2<f32>(0.0), size - 1.0));
    let held: vec4<f32> = textureLoad(history, held_at, 0);
    let bilinear: f32 = mix(1.0 - fraction.x, fraction.x, offset.x) * mix(1.0 - fraction.y, fraction.y, offset.y);
    let is_same: bool = held.y > 0.0 && abs(held.y - expected) <= expected * HISTORY_TOLERANCE;
    let weight: f32 = select(0.0, bilinear, is_same);

    carried += vec2<f32>(held.x, held.z) * weight;
    weights += weight;

    if (is_lit) {
      carried_light += textureLoad(light_history, held_at, 0).rgb * weight;
    }
  }

  if (weights < 1e-3) {
    return Searched(fresh, fresh_light);
  }

  // Range of the search around the pixel, which limits the reused visibility and light.
  var low: f32 = searched.x;
  var high: f32 = searched.x;
  var low_light: vec3<f32> = fresh_light.rgb;
  var high_light: vec3<f32> = fresh_light.rgb;

  for (var index: i32 = 0; index < 9; index++) {
    let neighbour_at: vec2<i32> = vec2<i32>(clamp(pixel + vec2<f32>(f32(index % 3 - 1), f32(index / 3 - 1)),
      vec2<f32>(0.0), size - 1.0));
    let neighbour: vec2<f32> = textureLoad(source, neighbour_at, 0).xy;

    if (neighbour.y > 0.0) {
      low = min(low, neighbour.x);
      high = max(high, neighbour.x);

      if (is_lit) {
        let neighbour_light: vec3<f32> = textureLoad(gathered, neighbour_at, 0).rgb;

        low_light = min(low_light, neighbour_light);
        high_light = max(high_light, neighbour_light);
      }
    }
  }

  let previous: f32 = clamp(carried.x / weights, low - HISTORY_MARGIN, high + HISTORY_MARGIN);
  let frames: f32 = min(round(carried.y / weights) + 1.0, occlusion.frames);
  let accumulated: vec4<f32> = vec4<f32>(mix(previous, searched.x, 1.0 / frames), searched.y, frames, 1.0);

  if (!is_lit || occlusion.has_light_history < 0.5) {
    return Searched(accumulated, fresh_light);
  }

  let margin: f32 = max(max(high_light.r, high_light.g), high_light.b) * LIGHT_HISTORY_MARGIN;
  let previous_light: vec3<f32> = clamp(carried_light / weights, max(low_light - margin, vec3<f32>(0.0)),
    high_light + margin);

  return Searched(accumulated, vec4<f32>(mix(previous_light, fresh_light.rgb, 1.0 / frames), 1.0));
}

@fragment
fn fs_accumulate(in: FullscreenVarying) -> @location(0) vec4<f32> {
  return accumulate(in.clip.xy, false).occlusion;
}

@fragment
fn fs_accumulate_lit(in: FullscreenVarying) -> SearchedTargets {
  let accumulated: Searched = accumulate(in.clip.xy, true);

  return SearchedTargets(accumulated.occlusion, accumulated.light);
}

// Returns the slope of the plane through the centre along one axis, towards the neighbour nearer in depth so an edge
// does not tilt it, or zero where neither is drawn.
fn filter_slope(center: f32, before: f32, after: f32) -> f32 {
  let is_after: bool = after > 0.0 && (before <= 0.0 || abs(after - center) < abs(center - before));

  return select(select(0.0, center - before, before > 0.0), after - center, is_after);
}

// Filters the accumulation, or the search alone, weighting each neighbour by its distance off the plane through the
// centre. With few frames gathered the kernel is 5x5 with half-weight edges, which holds each of the noise's 4x4 phases
// once; it narrows towards 3x3 as the frames gather them instead. The strength's curve is applied last. When `is_lit`,
// the light is filtered by the same weights and scaled by the intensity, with the distance in alpha.
fn filter_search(clip: vec2<f32>, is_lit: bool) -> Searched {
  let pixel: vec2<f32> = floor(clip);
  let last: vec2<f32> = vec2<f32>(textureDimensions(source)) - 1.0;
  let gathered_frames: vec3<f32> = textureLoad(source, vec2<i32>(pixel), 0).xyz;
  let center: vec2<f32> = gathered_frames.xy;
  // Share of the noise's phases gathered by the frames, zero for the search alone.
  let focus: f32 = saturate(gathered_frames.z / occlusion.frames);
  // Weights one and two pixels out, relative to the centre's 1.
  let ring: vec2<f32> = vec2<f32>(mix(1.0, 0.75, focus), mix(0.5, 0.25, focus));

  if (center.y <= 0.0) {
    return Searched(vec4<f32>(1.0, 0.0, 0.0, 1.0), vec4<f32>(0.0));
  }

  let left: f32 = textureLoad(source, vec2<i32>(max(pixel - vec2<f32>(1.0, 0.0), vec2<f32>(0.0))), 0).y;
  let right: f32 = textureLoad(source, vec2<i32>(min(pixel + vec2<f32>(1.0, 0.0), last)), 0).y;
  let up: f32 = textureLoad(source, vec2<i32>(max(pixel - vec2<f32>(0.0, 1.0), vec2<f32>(0.0))), 0).y;
  let down: f32 = textureLoad(source, vec2<i32>(min(pixel + vec2<f32>(0.0, 1.0), last)), 0).y;
  let slope: vec2<f32> = vec2<f32>(filter_slope(center.y, left, right), filter_slope(center.y, up, down));
  let tolerance: f32 = max(center.y * FILTER_TOLERANCE, 1e-3);
  var sum: f32 = 0.0;
  var light: vec3<f32> = vec3<f32>(0.0);
  var weights: f32 = 0.0;

  for (var y: i32 = -2; y <= 2; y++) {
    for (var x: i32 = -2; x <= 2; x++) {
      let offset: vec2<f32> = vec2<f32>(f32(x), f32(y));
      let at: vec2<i32> = vec2<i32>(clamp(pixel + offset, vec2<f32>(0.0), last));
      let texel: vec2<f32> = textureLoad(source, at, 0).xy;
      let edges: vec2<f32> = select(select(vec2<f32>(1.0), vec2<f32>(ring.x), abs(offset) > vec2<f32>(0.5)),
        vec2<f32>(ring.y), abs(offset) > vec2<f32>(1.5));
      let error: f32 = abs(texel.y - (center.y + dot(slope, offset))) / tolerance;
      let weight: f32 = select(0.0, edges.x * edges.y * saturate(1.0 - error), texel.y > 0.0);

      sum += texel.x * weight;
      weights += weight;

      if (is_lit) {
        light += textureLoad(gathered, at, 0).rgb * weight;
      }
    }
  }

  let visibility: f32 = clamp(sum / max(weights, 1e-4), 1e-4, 1.0);

  return Searched(
    vec4<f32>(pow(visibility, occlusion.power), center.y, 0.0, 1.0),
    vec4<f32>(light / max(weights, 1e-4) * occlusion.intensity, center.y),
  );
}

@fragment
fn fs_filter(in: FullscreenVarying) -> @location(0) vec4<f32> {
  return filter_search(in.clip.xy, false).occlusion;
}

@fragment
fn fs_filter_lit(in: FullscreenVarying) -> SearchedTargets {
  let filtered: Searched = filter_search(in.clip.xy, true);

  return SearchedTargets(filtered.occlusion, filtered.light);
}

@fragment
fn fs_filter_light(in: FullscreenVarying) -> @location(0) vec4<f32> {
  return filter_search(in.clip.xy, true).light;
}
