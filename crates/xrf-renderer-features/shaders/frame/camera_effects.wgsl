#import "common/fullscreen"
#import "common/noise"
#import "common/lens"
#import "generated/frame/camera_effects"

// Camera effects on the resolved frame, each stage a fullscreen triangle. They run after the resolve, so the temporal
// resolve and the upscalers never see a blurred edge whose motion no longer matches. Only the inputs stage reads the
// drawn depth and motion: the nearest depth and the longest motion of the drawn texels around each shown pixel.
//
// Depth of field gathers a thin lens's circle of confusion at half size, over tiles of the widest near and far circles,
// with the near circles spread to the tiles they reach (Jimenez, SIGGRAPH 2014; Abadie, SIGGRAPH 2018). A far sample
// covers a pixel by no more than the pixel's own circle, so the background does not bleed over what is in focus, while
// the near field spreads over both sides of its silhouette.
//
// Motion blur is a reconstruction filter along each tile's longest motion, which weights a sample by whether it stands
// in front of the pixel (McGuire et al., I3D 2012; Guertin et al., HPG 2014). The lens stage adds a vignette and
// chromatic aberration (`common/lens`).

// Side of a depth of field tile in half-size texels, 16 shown pixels (`CameraEffectsUniform::FOCUS_TILE`).
const FOCUS_TILE_TEXELS: i32 = 8;
const FOCUS_TILE_PIXELS: f32 = 16.0;
// Side of a block of the first motion reduction, in shown pixels (`CameraEffectsUniform::MOTION_BLOCK`).
const MOTION_BLOCK: i32 = 8;
// Samples of the depth of field gather, on a golden-angle spiral over the circle.
const FOCUS_SAMPLES: u32 = 48u;
const GOLDEN_ANGLE: f32 = 2.39996323;
// Gain from the near samples' share of the gather to the opacity of the near field.
const NEAR_COVERAGE: f32 = 2.0;
// Motion blur samples per pixel.
const MOTION_SAMPLES: u32 = 12u;
// Shown pixels of motion below which a tile is not blurred.
const MOTION_LEAST: f32 = 0.5;
// Depth difference at which one point is wholly in front of another: a share of the nearer distance, and at least so
// many metres.
const DEPTH_SOFTNESS: f32 = 0.02;
const DEPTH_SOFTNESS_LEAST: f32 = 0.05;

// Converts a stored depth to metres from the camera, using the projection's depth terms.
fn distance_of(stored: f32) -> f32 {
  let terms: vec4<f32> = camera_effects.depth;

  // An orthographic projection stores `z` scaled and offset; a perspective one divides it by `-z`.
  if (terms.w > 0.0) {
    return (terms.y - stored) / terms.x;
  }

  return terms.y / max(terms.x - stored * terms.z, 1e-9);
}

// Returns the radius of the circle of confusion in shown pixels at `distance` metres, clamped to the widest: positive
// behind the focus, negative in front of it.
fn confusion_of(distance: f32) -> f32 {
  let lens: vec4<f32> = camera_effects.lens;
  let z: f32 = max(distance, lens.y * 1.001);
  let diameter: f32 = lens.x * lens.y * (z - lens.z) / (z * (lens.z - lens.y));
  let widest: f32 = camera_effects.focus.x;

  return clamp(diameter * 0.5 * lens.w, -widest, widest);
}

// Loads a texel, clamped to the image's edges.
fn clamped(image: texture_2d<f32>, texel: vec2<i32>) -> vec4<f32> {
  return textureLoad(image, clamp(texel, vec2<i32>(0), vec2<i32>(textureDimensions(image)) - 1), 0);
}

// Returns the longer of two motions.
fn longer(first: vec2<f32>, second: vec2<f32>) -> vec2<f32> {
  return select(first, second, dot(second, second) > dot(first, first));
}

// Writes the distance in metres and the motion of a shown pixel: the nearest depth and the longest motion of the 3x3
// drawn texels around it. The motion is in shown pixels over half the shutter, clamped to the longest blur.
@fragment
fn fs_inputs(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let drawn: vec2<f32> = in.clip.xy * camera_effects.shown.zw * camera_effects.drawn.xy;
  let centre: vec2<i32> = vec2<i32>(floor(drawn));
  let last: vec2<i32> = vec2<i32>(camera_effects.drawn.xy) - 1;
  var nearest: f32 = 0.0;
  var motion: vec2<f32> = vec2<f32>(0.0);

  for (var y: i32 = -1; y <= 1; y++) {
    for (var x: i32 = -1; x <= 1; x++) {
      let texel: vec2<i32> = clamp(centre + vec2<i32>(x, y), vec2<i32>(0), last);

      // Depth is reversed, so the nearest stores the greatest value.
      nearest = max(nearest, textureLoad(depth_target, texel, 0));
      motion = longer(motion, textureLoad(motion_target, texel, 0).xy);
    }
  }

  let swept: vec2<f32> = motion * camera_effects.shown.xy * camera_effects.motion.x * 0.5;
  let length_of: f32 = length(swept);
  let held: vec2<f32> = swept * min(1.0, camera_effects.motion.y / max(length_of, 1e-6));

  return vec4<f32>(distance_of(nearest), held, 0.0);
}

// Writes the longest motion over a block of the shown frame.
@fragment
fn fs_motion_reduce(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let corner: vec2<i32> = vec2<i32>(in.clip.xy) * MOTION_BLOCK;
  let size: vec2<i32> = vec2<i32>(textureDimensions(inputs));
  var motion: vec2<f32> = vec2<f32>(0.0);

  for (var y: i32 = 0; y < MOTION_BLOCK; y++) {
    for (var x: i32 = 0; x < MOTION_BLOCK; x++) {
      let texel: vec2<i32> = corner + vec2<i32>(x, y);

      if (all(texel < size)) {
        motion = longer(motion, textureLoad(inputs, texel, 0).yz);
      }
    }
  }

  return vec4<f32>(motion, 0.0, 0.0);
}

// Writes the longest motion over a tile, from its blocks.
@fragment
fn fs_motion_tiles(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let blocks: i32 = i32(camera_effects.motion.z) / MOTION_BLOCK;
  let corner: vec2<i32> = vec2<i32>(in.clip.xy) * blocks;
  let size: vec2<i32> = vec2<i32>(textureDimensions(source));
  var motion: vec2<f32> = vec2<f32>(0.0);

  for (var y: i32 = 0; y < blocks; y++) {
    for (var x: i32 = 0; x < blocks; x++) {
      let texel: vec2<i32> = corner + vec2<i32>(x, y);

      if (all(texel < size)) {
        motion = longer(motion, textureLoad(source, texel, 0).xy);
      }
    }
  }

  return vec4<f32>(motion, 0.0, 0.0);
}

// Writes the longest motion over a tile and its eight neighbours, the only ones that can blur into it.
@fragment
fn fs_motion_neighbours(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let tile: vec2<i32> = vec2<i32>(in.clip.xy);
  var motion: vec2<f32> = vec2<f32>(0.0);

  for (var y: i32 = -1; y <= 1; y++) {
    for (var x: i32 = -1; x <= 1; x++) {
      motion = longer(motion, clamped(source, tile + vec2<i32>(x, y)).xy);
    }
  }

  return vec4<f32>(motion, 0.0, 0.0);
}

// Returns from 0 to 1 how much `nearer` is in front of `farther`, softened over a span that grows with distance.
fn in_front(nearer: f32, farther: f32) -> f32 {
  let softness: f32 = max(DEPTH_SOFTNESS * min(nearer, farther), DEPTH_SOFTNESS_LEAST);

  return saturate(1.0 - (nearer - farther) / softness);
}

// Weighs a sample `offset` pixels away under a blur of `radius`, falling linearly to zero at the radius.
fn cone(offset: f32, radius: f32) -> f32 {
  return saturate(1.0 - offset / max(radius, 1e-3));
}

// Weighs a sample `offset` pixels away under a blur of `radius`, full within it, with a soft edge.
fn cylinder(offset: f32, radius: f32) -> f32 {
  return 1.0 - smoothstep(0.95 * radius, 1.05 * radius, offset);
}

// Blurs the frame along its tile's longest motion, weighting each sample by whether it blurs over the pixel or the
// pixel over it. Noise shifts the tile lookup, which hides the tile edges.
@fragment
fn fs_motion_blur(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let pixel: vec2<f32> = in.clip.xy;
  let texel: vec2<i32> = vec2<i32>(pixel);
  let colour: vec4<f32> = textureLoad(source, texel, 0);
  let noise: vec2<f32> = gradient_noise_2(pixel);
  let tile: f32 = camera_effects.motion.z;
  let tile_texel: vec2<i32> = vec2<i32>(floor((pixel + (noise - 0.5) * tile * 0.5) / tile));
  let widest: vec2<f32> = clamped(tiles, tile_texel).xy;
  let widest_length: f32 = length(widest);

  if (widest_length < MOTION_LEAST) {
    return colour;
  }

  let centre: vec4<f32> = textureLoad(inputs, texel, 0);
  let centre_length: f32 = max(length(centre.yz), MOTION_LEAST);
  var weight: f32 = 1.0 / centre_length;
  var sum: vec3<f32> = colour.rgb * weight;

  for (var index: u32 = 0u; index < MOTION_SAMPLES; index++) {
    let along: f32 = mix(-1.0, 1.0, (f32(index) + noise.x) / f32(MOTION_SAMPLES));
    let offset: f32 = abs(along) * widest_length;
    let sample_texel: vec2<i32> = vec2<i32>(floor(pixel + widest * along));
    let sample_inputs: vec4<f32> = clamped(inputs, sample_texel);
    let sample_length: f32 = length(sample_inputs.yz);
    let front: f32 = in_front(centre.x, sample_inputs.x);
    let back: f32 = in_front(sample_inputs.x, centre.x);
    let covered: f32 = back * cone(offset, sample_length) + front * cone(offset, centre_length)
      + 2.0 * cylinder(offset, sample_length) * cylinder(offset, centre_length);

    weight += covered;
    sum += clamped(source, sample_texel).rgb * covered;
  }

  return vec4<f32>(sum / weight, colour.a);
}

// Writes the frame at half size with the circle of confusion of the nearest of the four pixels in alpha. The average is
// weighted down by brightness, so a lone bright pixel does not flare into a disc.
@fragment
fn fs_focus_reduce(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let corner: vec2<i32> = vec2<i32>(in.clip.xy) * 2;
  var sum: vec3<f32> = vec3<f32>(0.0);
  var weight: f32 = 0.0;
  var nearest: f32 = 3.4e38;

  for (var y: i32 = 0; y < 2; y++) {
    for (var x: i32 = 0; x < 2; x++) {
      let texel: vec2<i32> = corner + vec2<i32>(x, y);
      let colour: vec3<f32> = clamped(source, texel).rgb;
      let share: f32 = 1.0 / (1.0 + max(colour.r, max(colour.g, colour.b)));

      sum += colour * share;
      weight += share;
      nearest = min(nearest, clamped(inputs, texel).x);
    }
  }

  return vec4<f32>(sum / weight, confusion_of(nearest));
}

// Writes the widest near and far circles over a tile of the half-size frame.
@fragment
fn fs_focus_tiles(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let corner: vec2<i32> = vec2<i32>(in.clip.xy) * FOCUS_TILE_TEXELS;
  let size: vec2<i32> = vec2<i32>(textureDimensions(source));
  var near: f32 = 0.0;
  var far: f32 = 0.0;

  for (var y: i32 = 0; y < FOCUS_TILE_TEXELS; y++) {
    for (var x: i32 = 0; x < FOCUS_TILE_TEXELS; x++) {
      let texel: vec2<i32> = corner + vec2<i32>(x, y);

      if (all(texel < size)) {
        let confusion: f32 = textureLoad(source, texel, 0).a;

        near = max(near, -confusion);
        far = max(far, confusion);
      }
    }
  }

  return vec4<f32>(near, far, 0.0, 0.0);
}

// Widens a tile's near circle to the widest neighbouring one that reaches it. The far circle stays its own, since the
// background never spreads over what is in front.
@fragment
fn fs_focus_dilate(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let tile: vec2<i32> = vec2<i32>(in.clip.xy);
  let reach: i32 = i32(camera_effects.focus.z);
  let own: vec4<f32> = clamped(source, tile);
  var near: f32 = own.x;

  for (var y: i32 = -reach; y <= reach; y++) {
    for (var x: i32 = -reach; x <= reach; x++) {
      let neighbour: f32 = clamped(source, tile + vec2<i32>(x, y)).x;
      let between: f32 = f32(max(max(abs(x), abs(y)) - 1, 0)) * FOCUS_TILE_PIXELS;

      if (neighbour > between) {
        near = max(near, neighbour);
      }
    }
  }

  return vec4<f32>(near, own.y, 0.0, 0.0);
}

// Gathers the half-size frame over the widest circle that reaches each texel, near and far apart. A far sample covers
// the texel by no more than the texel's own circle, a near one by its own. Alpha holds the near field's coverage for
// the combine.
@fragment
fn fs_focus_gather(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let pixel: vec2<f32> = in.clip.xy;
  let texel: vec2<i32> = vec2<i32>(pixel);
  let centre: vec4<f32> = textureLoad(source, texel, 0);
  let circles: vec4<f32> = clamped(tiles, texel / FOCUS_TILE_TEXELS);
  // Radii are in half-size texels from here on.
  let own: f32 = max(centre.a, 0.0) * 0.5;
  let radius: f32 = max(circles.x * 0.5, abs(centre.a) * 0.5);

  if (radius < 0.5) {
    return vec4<f32>(centre.rgb, 0.0);
  }

  let size: vec2<f32> = vec2<f32>(textureDimensions(source));
  let turn: f32 = gradient_noise(pixel) * 6.2831853;
  var far_sum: vec3<f32> = vec3<f32>(0.0);
  var far_weight: f32 = 0.0;
  var near_sum: vec3<f32> = vec3<f32>(0.0);
  var near_weight: f32 = 0.0;

  for (var index: u32 = 0u; index < FOCUS_SAMPLES; index++) {
    let distance: f32 = sqrt((f32(index) + 0.5) / f32(FOCUS_SAMPLES)) * radius;
    let angle: f32 = f32(index) * GOLDEN_ANGLE + turn;
    let at: vec2<f32> = (pixel + vec2<f32>(cos(angle), sin(angle)) * distance) / size;
    let sampled: vec4<f32> = textureSampleLevel(source, source_sampler, at, 0.0);
    let confusion: f32 = sampled.a * 0.5;
    let far: f32 = saturate(min(max(confusion, 0.0), own) - distance + 1.0);
    let near: f32 = saturate(-confusion - distance + 1.0);

    far_sum += sampled.rgb * far;
    far_weight += far;
    near_sum += sampled.rgb * near;
    near_weight += near;
  }

  let far_colour: vec3<f32> = select(centre.rgb, far_sum / far_weight, far_weight > 0.0);
  let near_colour: vec3<f32> = select(centre.rgb, near_sum / near_weight, near_weight > 0.0);
  let coverage: f32 = saturate(near_weight / f32(FOCUS_SAMPLES) * NEAR_COVERAGE);

  return vec4<f32>(mix(far_colour, near_colour, coverage), coverage);
}

// Blends the gathered frame over the sharp one by the pixel's own circle or by the near field's coverage.
@fragment
fn fs_focus_combine(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let texel: vec2<i32> = vec2<i32>(in.clip.xy);
  let sharp: vec4<f32> = textureLoad(source, texel, 0);
  let blurred: vec4<f32> = textureSampleLevel(beside, source_sampler, in.clip.xy * camera_effects.shown.zw, 0.0);
  let confusion: f32 = confusion_of(textureLoad(inputs, texel, 0).x);
  let share: f32 = max(smoothstep(0.5, 2.0, abs(confusion)), blurred.a);

  return vec4<f32>(mix(sharp.rgb, blurred.rgb, share), sharp.a);
}

// Applies chromatic aberration and the vignette to the linear frame.
@fragment
fn fs_lens(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let uv: vec2<f32> = in.clip.xy * camera_effects.shown.zw;
  let optics: vec4<f32> = camera_effects.optics;
  var colour: vec4<f32> = textureLoad(source, vec2<i32>(in.clip.xy), 0);

  if (optics.w > 0.0) {
    colour = vec4<f32>(lens_aberrated(source, source_sampler, uv, optics.w), colour.a);
  }

  return vec4<f32>(colour.rgb * lens_vignette(uv, optics.xy, optics.z), colour.a);
}
