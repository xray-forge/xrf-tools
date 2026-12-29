#import "common/noise"
#import "common/camera"
#import "common/fullscreen"
#import "common/lighting"
#import "common/occlusion"
#import "common/octahedral"
#import "common/present"
#import "common/rcas"
#import "common/reflection_end"
#import "common/debug_colours"
#import "common/luminance"
#import "common/srgb"
#import "common/display_transform"
#import "common/lens"

// Draws the viewport's finished scene into its rectangle of the window, or, for a debug view, one of the targets the
// scene was built from.

// The scene, the targets a debug view shows, the present uniform, and the upscaled frame or the scene again. Then the
// bloom, finished in the engine's 256-square target or at half the frame's size for the mip chain; the indirect light,
// gathered at half size or traced at its own; and the reflections with how their rays ended, at the size they are
// traced at.
#import "generated/frame/present"

const VIEW_ALBEDO: u32 = 1u;
const VIEW_GLOSS: u32 = 2u;
const VIEW_NORMAL: u32 = 3u;
const VIEW_HEMI: u32 = 4u;
const VIEW_SUN: u32 = 5u;
const VIEW_MATERIAL: u32 = 6u;
const VIEW_DEPTH: u32 = 7u;
const VIEW_LIGHT: u32 = 8u;
const VIEW_MOTION_VECTORS: u32 = 10u;
const VIEW_INDIRECT_LIGHT: u32 = 11u;
const VIEW_REFLECTIONS: u32 = 12u;
const VIEW_REFLECTION_ENDS: u32 = 13u;
const VIEW_PARALLAX: u32 = 14u;
const VIEW_NORMAL_MAPS: u32 = 15u;
const VIEW_HEIGHT_MAPS: u32 = 16u;
const VIEW_LUMINANCE: u32 = 17u;
const VIEW_ALBEDO_RANGE: u32 = 18u;
const VIEW_OVERDRAW: u32 = 19u;
const VIEW_QUAD_OVERDRAW: u32 = 20u;
const VIEW_CASCADES: u32 = 21u;
const VIEW_LIGHTS_PER_CLUSTER: u32 = 22u;
const VIEW_SAMPLED_MIP: u32 = 23u;
const VIEW_SPECULAR: u32 = 24u;
const VIEW_DETAIL_SUN: u32 = 25u;
const VIEW_DETAIL_HEMI: u32 = 26u;
const VIEW_DETAIL_LIGHT: u32 = 27u;
const VIEW_AI_HIGH_COVER: u32 = 28u;
const VIEW_AI_LOW_COVER: u32 = 29u;
const VIEW_AI_LINKS: u32 = 30u;
const VIEW_GBUFFER_FLAGS: u32 = 31u;
// First of FSR's debug views, which FSR draws in place of the frame it resolved.
const VIEW_FSR_FIRST: u32 = 32u;
// Colour of the reflections view where no ray was traced and the cube is used.
const REFLECTION_MISS: vec3<f32> = vec3<f32>(0.05, 0.1, 0.45);
// Drawn pixels of motion that span black to full colour in the motion view, per axis.
const MOTION_VIEW_RANGE: f32 = 16.0;

// Values of `is_bloomed` for the engine's bloom and for the mip chain.
const BLOOM_ENGINE: u32 = 1u;
const BLOOM_MIP_CHAIN: u32 = 2u;

// Metres the depth view spans, logarithmically, so both a metre and a kilometre can be read.
const DEPTH_VIEW_RANGE: f32 = 5000.0;


// Plausible range of linear albedo in the albedo range view, and the colours shown below and above it.
const ALBEDO_LEAST: f32 = 0.03;
const ALBEDO_MOST: f32 = 0.9;
const ALBEDO_UNDER: vec3<f32> = vec3<f32>(0.1, 0.25, 0.95);
const ALBEDO_OVER: vec3<f32> = vec3<f32>(0.95, 0.15, 0.1);

// Brightness of the albedo in the detail slot, AI map and G-buffer flags views where they have nothing to show.
const ALBEDO_DIM: f32 = 0.25;

// Colours of the G-buffer flags view by kind of surface, and the share a plant not lit as foliage keeps.
const FLAGS_GRASS: vec3<f32> = vec3<f32>(0.55, 0.9, 0.25);
const FLAGS_LEAVES: vec3<f32> = vec3<f32>(0.1, 0.5, 0.15);
const FLAGS_EMISSIVE: vec3<f32> = vec3<f32>(1.0, 0.85, 0.2);
const FLAGS_TERRAIN: vec3<f32> = vec3<f32>(0.6, 0.4, 0.2);
const FLAGS_RELIEF: vec3<f32> = vec3<f32>(0.3, 0.45, 0.95);
const FLAGS_UNLIT_PLANT: f32 = 0.6;

// Returns the colour of a surface by the first of its G-buffer flags: grass, leaves (a plant that is not grass),
// self-lit, terrain, steep parallax. A plant not lit as foliage is dimmer, and any other surface is a dim grey of its
// albedo. The selection and motion flags are not shown.
fn gbuffer_flags_colour(flags: f32, albedo: vec3<f32>) -> vec3<f32> {
  let foliage: f32 = select(FLAGS_UNLIT_PLANT, 1.0, has_gbuffer_flag(flags, GBUFFER_FLAG_FLORA));

  if (has_gbuffer_flag(flags, GBUFFER_FLAG_GRASS)) {
    return FLAGS_GRASS * foliage;
  }

  if (has_gbuffer_flag(flags, GBUFFER_FLAG_PLANT)) {
    return FLAGS_LEAVES * foliage;
  }

  if (has_gbuffer_flag(flags, GBUFFER_FLAG_EMISSIVE)) {
    return FLAGS_EMISSIVE;
  }

  if (has_gbuffer_flag(flags, GBUFFER_FLAG_TERRAIN)) {
    return FLAGS_TERRAIN;
  }

  if (has_gbuffer_flag(flags, GBUFFER_FLAG_RELIEF)) {
    return FLAGS_RELIEF;
  }

  return vec3<f32>(luminance(albedo) * ALBEDO_DIM);
}

// Counts at which the overdraw, quad overdraw and lights per cluster views reach red.
const OVERDRAW_MOST: f32 = 8.0;
const QUAD_OVERDRAW_MOST: f32 = 4.0;
const LIGHTS_MOST: f32 = 16.0;

// Share of a cascade's tint kept in its shadow, and the period and width in drawn texels of the stripes that mark the
// grass's reach.
const CASCADE_SHADOWED: f32 = 0.35;
const GRASS_STRIPE_PERIOD: i32 = 8;
const GRASS_STRIPE_WIDTH: i32 = 2;

// One step of the 8-bit window.
const OUTPUT_STEP: f32 = 1.0 / 255.0;

// Returns up to half a step either way of interleaved gradient noise (Jimenez, 2014), which turns the banding of a flat
// gradient into fine grain.
fn output_dither(pixel: vec2<f32>) -> vec3<f32> {
  let noise: f32 = gradient_noise(pixel);

  return vec3<f32>((noise - 0.5) * OUTPUT_STEP);
}

// Most the grain at full strength moves a displayed value either way.
const GRAIN_REACH: f32 = 0.15;

// Adds the camera's film grain (`Present::grain`) to a displayed colour, by its brightness. It goes after the display
// transform, as film's grain is seen, and before the window's dither.
fn on_film(color: vec3<f32>, pixel: vec2<f32>) -> vec3<f32> {
  if (present.grain.x <= 0.0) {
    return color;
  }

  let grain: f32 = lens_grain(pixel, present.grain.y, u32(present.grain.z));

  return color + grain * present.grain.x * GRAIN_REACH * lens_grain_response(luminance(color));
}

// Returns the debug view's target at a texel, as a colour.
fn shown_target(texel: vec2<i32>) -> vec3<f32> {
  let stored: f32 = textureLoad(depth_target, texel, 0);
  let distance: f32 = -camera_view_position(vec2<f32>(texel) + 0.5, stored).z;

  switch (present.view) {
    case VIEW_ALBEDO: {
      return textureLoad(albedo_target, texel, 0).rgb;
    }
    case VIEW_GLOSS: {
      return vec3<f32>(textureLoad(albedo_target, texel, 0).a);
    }
    case VIEW_NORMAL: {
      return octahedral_decode(textureLoad(normal_target, texel, 0).xy) * 0.5 + 0.5;
    }
    case VIEW_HEMI: {
      return vec3<f32>(textureLoad(material_target, texel, 0).x);
    }
    case VIEW_SUN: {
      return vec3<f32>(textureLoad(material_target, texel, 0).y);
    }
    case VIEW_MATERIAL: {
      return vec3<f32>(textureLoad(material_target, texel, 0).z);
    }
    case VIEW_DEPTH: {
      return vec3<f32>(select(log(distance + 1.0) / log(DEPTH_VIEW_RANGE + 1.0), 1.0, stored <= 0.0));
    }
    case VIEW_LIGHT: {
      return textureLoad(light_target, texel, 0).rgb;
    }
    case VIEW_SPECULAR: {
      return vec3<f32>(textureLoad(light_target, texel, 0).a);
    }
    case VIEW_MOTION_VECTORS: {
      let pixels: vec2<f32> = textureLoad(motion_target, texel, 0).xy * camera.viewport.xy;

      return vec3<f32>(pixels / MOTION_VIEW_RANGE + 0.5, 0.5);
    }
    case VIEW_INDIRECT_LIGHT: {
      let is_gathered: bool = present.is_indirect != 0u && stored > 0.0;

      if (!is_gathered) {
        return vec3<f32>(0.0);
      }

      return upsampled_light(indirect_light, vec2<f32>(texel), distance);
    }
    case VIEW_REFLECTIONS: {
      if (present.is_reflected == 0u || stored <= 0.0) {
        return vec3<f32>(0.0);
      }

      let traced: vec4<f32> = textureLoad(reflections, min(texel, vec2<i32>(textureDimensions(reflections)) - 1), 0);

      if (traced.a < 0.0) {
        return REFLECTION_MISS;
      }

      // The traced light as the display value combine adds to a dry surface, in the engine's units: divided by the
      // light's scale, and encoded where the light is summed. Alpha is the distance of the hit.
      let met: vec3<f32> = max(traced.rgb, vec3<f32>(0.0)) / max(light_scale(lighting), 1e-12);

      return select(met, srgb_encoded(met), is_light_summed(lighting));
    }
    // For these views the G-buffer writes the parallax, bumps, heights or sampled mip into the albedo.
    case VIEW_PARALLAX, VIEW_NORMAL_MAPS, VIEW_HEIGHT_MAPS, VIEW_SAMPLED_MIP: {
      return textureLoad(albedo_target, texel, 0).rgb;
    }
    case VIEW_LUMINANCE: {
      let shown: f32 = luminance(textureLoad(scene, texel, 0).rgb);

      return stop_colour(log2(max(shown, 1e-6) / MIDDLE_GREY));
    }
    case VIEW_ALBEDO_RANGE: {
      if (stored <= 0.0) {
        return vec3<f32>(0.0);
      }

      let albedo: vec3<f32> = textureLoad(albedo_target, texel, 0).rgb;
      let linear: f32 = luminance(srgb_decoded(albedo));
      let grey: vec3<f32> = vec3<f32>(luminance(albedo));

      return select(select(grey, ALBEDO_OVER, linear > ALBEDO_MOST), ALBEDO_UNDER, linear < ALBEDO_LEAST);
    }
    // The overdraw pass adds one to the light target per surface drawn over the pixel.
    case VIEW_OVERDRAW: {
      return count_colour(textureLoad(light_target, texel, 0).x, OVERDRAW_MOST);
    }
    // The quad overdraw pass writes the number of triangles in the pixel's quad to the light target.
    case VIEW_QUAD_OVERDRAW: {
      return count_colour(textureLoad(light_target, texel, 0).x, QUAD_OVERDRAW_MOST);
    }
    // The lights pass writes the cluster's count to the light target; the sun writes zero.
    case VIEW_LIGHTS_PER_CLUSTER: {
      if (stored <= 0.0) {
        return vec3<f32>(0.0);
      }

      return count_colour(textureLoad(light_target, texel, 0).x, LIGHTS_MOST);
    }
    // The sun's pass writes the pixel's cascade, counted from one, and the visible share of the sun.
    case VIEW_CASCADES: {
      if (stored <= 0.0) {
        return vec3<f32>(0.0);
      }

      let sun: vec4<f32> = textureLoad(light_target, texel, 0);
      let shown: vec3<f32> = cascade_colour(sun.x) * mix(CASCADE_SHADOWED, 1.0, saturate(sun.y));
      let is_stripe: bool = (texel.x + texel.y) % GRASS_STRIPE_PERIOD < GRASS_STRIPE_WIDTH;

      return select(shown, mix(shown, vec3<f32>(1.0), 0.6), distance < present.inspect.x && is_stripe);
    }
    // The grass writes the slot's value, or the AI map the node's, over the light target, with alpha 1 where there is
    // one.
    case VIEW_DETAIL_SUN, VIEW_DETAIL_HEMI, VIEW_DETAIL_LIGHT, VIEW_AI_HIGH_COVER, VIEW_AI_LOW_COVER, VIEW_AI_LINKS: {
      let slot: vec4<f32> = textureLoad(light_target, texel, 0);

      if (slot.a > 0.5) {
        return slot.rgb;
      }

      return vec3<f32>(select(0.0, luminance(textureLoad(albedo_target, texel, 0).rgb) * ALBEDO_DIM, stored > 0.0));
    }
    case VIEW_GBUFFER_FLAGS: {
      if (stored <= 0.0) {
        return vec3<f32>(0.0);
      }

      return gbuffer_flags_colour(textureLoad(material_target, texel, 0).a, textureLoad(albedo_target, texel, 0).rgb);
    }
    case VIEW_REFLECTION_ENDS: {
      if (present.is_reflected == 0u || stored <= 0.0) {
        return vec3<f32>(0.0);
      }

      let last: vec2<i32> = vec2<i32>(textureDimensions(reflection_ends)) - 1;
      let traced: vec2<i32> = clamp(vec2<i32>(vec2<f32>(texel) / present.reflection_ratio), vec2<i32>(0), last);

      return reflection_end_colour(reflection_end_code(textureLoad(reflection_ends, traced, 0).x));
    }
    default: {
      let is_searched: bool = present.is_occluded != 0u && stored > 0.0;

      return vec3<f32>(select(1.0, upsampled_occlusion(occlusion_target, vec2<f32>(texel), distance), is_searched));
    }
  }
}

// `img_corrections` of the extended engine's `combine_2`: exposes the finished frame, grades its mid tones towards a
// colour, saturates it and applies its gamma.
fn corrected(color: vec3<f32>) -> vec3<f32> {
  let luminance_vector: vec3<f32> = vec3<f32>(0.2125, 0.7154, 0.0721);
  var image: vec3<f32> = color * present.corrections.x;
  let luminance: f32 = dot(image, luminance_vector);

  if (any(present.grading.rgb > vec3<f32>(0.0))) {
    let graded: vec3<f32> = mix(mix(vec3<f32>(0.0), present.grading.rgb, saturate(luminance * 2.0)), vec3<f32>(1.0),
      saturate(luminance - 0.5) * 2.0);

    image = saturate(mix(image, graded, saturate(luminance * 0.15)));
  }

  image = mix(image, vec3<f32>(dot(image, luminance_vector)), 1.0 - present.corrections.z);

  return pow(max(image, vec3<f32>(0.0)), vec3<f32>(1.0 / present.corrections.y));
}

// Reach of a selection's outline in drawn texels, and the share of its colour that tints the selected surface.
const SELECTION_REACH: i32 = 2;
const SELECTION_TINT: f32 = 0.15;

// Returns whether the G-buffer marks a drawn texel as selected, clamped to the target's edges.
fn is_marked(texel: vec2<i32>) -> bool {
  let last: vec2<i32> = vec2<i32>(camera.viewport.xy) - 1;

  return has_gbuffer_flag(textureLoad(material_target, clamp(texel, vec2<i32>(0), last), 0).a, GBUFFER_FLAG_SELECTED);
}

// Returns the share of the selection's colour at a texel: 1 on the outline, the tint inside, and 0 elsewhere.
fn selection_share(texel: vec2<i32>) -> f32 {
  if (present.selection.w == 0.0) {
    return 0.0;
  }

  if (is_marked(texel)) {
    return SELECTION_TINT;
  }

  for (var y: i32 = -SELECTION_REACH; y <= SELECTION_REACH; y += 1) {
    for (var x: i32 = -SELECTION_REACH; x <= SELECTION_REACH; x += 1) {
      if (is_marked(texel + vec2<i32>(x, y))) {
        return 1.0;
      }
    }
  }

  return 0.0;
}

// Reach of a marked model's outline in drawn texels, the share of its colour that tints it, and for a faded texel the
// share of grey and of light kept.
const MARK_REACH: i32 = 1;
const MARK_TINT: f32 = 0.15;
const REST_GREY: f32 = 0.85;
const REST_DIM: f32 = 0.35;

// Returns the helper colour marked at a drawn texel, with alpha 1 where there is one, clamped to the target's edges.
fn mark_at(texel: vec2<i32>) -> vec4<f32> {
  let last: vec2<i32> = vec2<i32>(camera.viewport.xy) - 1;

  return textureLoad(mark_target, clamp(texel, vec2<i32>(0), last), 0);
}

// Lays the marks and the selection over a displayed colour. A marked model is tinted and outlined in its helper's
// colour, texels under neither a mark nor the selection are greyed and dimmed where the rest fades, and the selection's
// outline and tint go on top.
fn laid_over(color: vec3<f32>, texel: vec2<i32>) -> vec3<f32> {
  let selected: f32 = selection_share(texel);
  var shown: vec3<f32> = color;
  var is_covered: bool = selected > 0.0;

  if (present.marks.x != 0.0) {
    let own: vec4<f32> = mark_at(texel);

    if (own.a > 0.5) {
      shown = mix(shown, own.rgb, MARK_TINT);
      is_covered = true;
    } else {
      for (var y: i32 = -MARK_REACH; y <= MARK_REACH && !is_covered; y += 1) {
        for (var x: i32 = -MARK_REACH; x <= MARK_REACH; x += 1) {
          let near: vec4<f32> = mark_at(texel + vec2<i32>(x, y));

          if (near.a > 0.5) {
            shown = near.rgb;
            is_covered = true;
            break;
          }
        }
      }
    }
  }

  if (present.marks.y != 0.0 && !is_covered) {
    shown = mix(shown, vec3<f32>(luminance(shown)), REST_GREY) * REST_DIM;
  }

  return mix(shown, present.selection.rgb, selected);
}

// Returns the drawn texel under a viewport pixel.
fn drawn_texel(pixel: vec2<f32>) -> vec2<i32> {
  return to_drawn_texel(pixel, camera.viewport.xy, present.size);
}

// Returns the finished frame at a viewport pixel, clamped to its edges: the upscaled image, or the scene when there is
// none.
fn finished_texel(pixel: vec2<f32>) -> vec3<f32> {
  let at: vec2<f32> = clamp(pixel, vec2<f32>(0.0), present.size - 1.0);

  if (present.is_upscaled != 0u) {
    return textureLoad(upscaled, vec2<i32>(at), 0).rgb;
  }

  return textureLoad(scene, drawn_texel(at), 0).rgb;
}

// Returns the finished frame at a pixel, sharpened by RCAS where no pass did (`Present::sharpening`).
fn shown_image(pixel: vec2<f32>) -> vec3<f32> {
  let e: vec3<f32> = finished_texel(pixel);

  if (present.sharpening.x <= 0.0) {
    return e;
  }

  let b: vec3<f32> = finished_texel(pixel + vec2<f32>(0.0, -1.0));
  let d: vec3<f32> = finished_texel(pixel + vec2<f32>(-1.0, 0.0));
  let f: vec3<f32> = finished_texel(pixel + vec2<f32>(1.0, 0.0));
  let h: vec3<f32> = finished_texel(pixel + vec2<f32>(0.0, 1.0));

  return rcas_sharpen_stored(b, d, e, f, h, present.sharpening.x, u32(present.display.x) != DISPLAY_AS_IS);
}

// Adds `combine_2`'s bloom to a colour at a pixel, as `combine_bloom` does. Its blur by the distortion's `z` is applied
// before the resolve (`frame/distort.wgsl`).
fn engine_bloomed(color: vec3<f32>, pixel: vec2<f32>) -> vec3<f32> {
  let bloom: vec4<f32> = textureSampleLevel(bloom_target, bloom_sampler, (pixel + 0.5) / present.size, 0.0);

  return color + bloom.rgb * bloom.a;
}

// Draws the viewport's frame, debug views included, faded to black by the camera host's cover over a jump
// (`present.corrections.w`), so the frame that first draws the new place is the one blacked out.
@fragment
fn fs_present(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let shown: vec4<f32> = presented(in);

  return vec4<f32>(shown.rgb * (1.0 - present.corrections.w), shown.a);
}

// Returns the viewport's colour at a pixel before any fade: a debug view or the finished scene.
fn presented(in: FullscreenVarying) -> vec4<f32> {
  let pixel: vec2<f32> = floor(in.clip.xy - present.origin);
  let texel: vec2<i32> = drawn_texel(pixel);

  // FSR's debug views are shown as FSR drew them.
  if (present.view >= VIEW_FSR_FIRST) {
    return vec4<f32>(finished_texel(pixel), 1.0);
  }

  if (present.view != 0u) {
    return vec4<f32>(saturate(shown_target(texel)), 1.0);
  }

  // `combine_2`'s `USE_DISTORT`, both move and blur, is applied before the resolve (`frame/distort.wgsl`).
  let drawn: vec3<f32> = shown_image(pixel);
  let display: vec4<f32> = present.display;
  // Under linear lighting the engine's bloom is linear light and joins the scene before the display transform;
  // otherwise it joins the displayed frame after, as in `combine_2`.
  let is_bloom_light: bool = present.is_bloomed == BLOOM_ENGINE && u32(display.x) >= DISPLAY_ENGINE_ENCODED;
  var light: vec3<f32> = drawn;

  if (is_bloom_light) {
    light = engine_bloomed(drawn, pixel);
  }

  // Linear light is converted here by the engine's curve or linear lighting's display transform, before everything the
  // engine lays over its displayed frame.
  var color: vec3<f32> = shown_for_display(light, display);

  // Screen the mip-chain bloom over the frame, `1 - (1 - img)(1 - bloom)`, before the corrections.
  if (present.is_bloomed == BLOOM_MIP_CHAIN) {
    let bloom: vec3<f32> = textureSampleLevel(bloom_target, bloom_sampler, (pixel + 0.5) / present.size, 0.0).rgb;
    let finished: vec3<f32> = on_film(corrected(1.0 - (1.0 - saturate(color)) * (1.0 - bloom)), pixel);
    return vec4<f32>(laid_over(finished, texel) + output_dither(in.clip.xy), 1.0);
  }

  // Add the engine's bloom to the displayed frame, as `combine_2` does.
  if (present.is_bloomed == BLOOM_ENGINE && !is_bloom_light) {
    color = engine_bloomed(color, pixel);
  }

  return vec4<f32>(laid_over(on_film(corrected(color), pixel), texel) + output_dither(in.clip.xy), 1.0);
}
