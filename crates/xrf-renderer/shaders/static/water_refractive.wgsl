#import "common/water_surface"
#import "common/fog_colour"
#import "common/scene_light"
#import "common/display_transform"
#import "common/water_refractive"
#import "common/water_reflection_read"
#import "common/rain_rings"
#import "common/ray_guides"
#import "generated/static/water_refractive"

// Draws the refractive water. Its waves are four turned layers of the normal map, moved by a parallax over the waves'
// height, with a wind layer and the rain's ripples over them, all driven by the weather's wind.

// Wave strength, across and down, at the calmest and in the strongest wind: the share of the screen the waves' normal
// moves what lies under the water. The refraction strength scales both.
const WAVES_CALM: vec2<f32> = vec2<f32>(0.03, 0.1);
const WAVES_WINDY: vec2<f32> = vec2<f32>(0.1, 0.2);

// Most parallax steps, looking along the surface, and the distance in metres past which it takes a single step.
const PARALLAX_STEPS: f32 = 16.0;
const PARALLAX_DISTANCE: f32 = 25.0;

// Wave coordinates in one metre of the level, before the tiling. They follow the world position, the engine's `x` and
// `-z`, instead of the water mesh's UVs as the engine does, since levels map those piece by piece and the waves would
// break along the seams.
const WAVE_WORLD_SCALE: f32 = 0.3;

// Tiling of the base coordinate.
const REFRACTIVE_TILING: f32 = 1.5;

// Four wave layers of the normal map, by the cosine and sine of their turn (0, 61, 137 and 223 degrees), their tiling
// and their weight. The tilings are powers of the golden ratio, so no two repeat together.
//
// Each layer runs along its own axis, long waves faster than short ones. The scrolls are in `refractive.wave_layers`,
// advanced by `RefractiveWaterScroll`.
const WAVE_TURN_COS: vec4<f32> = vec4<f32>(1.0, 0.484810, -0.731354, -0.731354);
const WAVE_TURN_SIN: vec4<f32> = vec4<f32>(0.0, 0.874620, 0.681998, -0.681998);
const WAVE_TILES: vec4<f32> = vec4<f32>(1.0, 1.618034, 0.618034, 0.381966);
const WAVE_WEIGHTS: vec4<f32> = vec4<f32>(0.35, 0.25, 0.25, 0.15);

// Calm and rippled patches: frequency of a noise over the level, about 70 m across and drifting with the flow, and the
// share of their strength the waves keep in a calm patch. The variation scales the effect.
const PATCH_SCALE: f32 = 0.015;
const PATCH_CALM: f32 = 0.4;

// Tiling of the wind layer's map and of the rain ripples' map against the waves' coordinates, then the further tiling
// of the ripples' second and third reads. Each read has its own scroll, advanced by `RefractiveWaterScroll`.
const GUST_SCALE: f32 = 0.1;
const RIPPLE_MAP_SCALE: f32 = 0.6;
const RIPPLE_LAYER_SCALES: vec2<f32> = vec2<f32>(0.61, 0.87);

// Metres over which the finer layers give way to the coarsest, since distant detail only shimmers.
const BROAD_NEAR: f32 = 5.0;
const BROAD_FAR: f32 = 60.0;

// Share of their slope the waves keep when filtered at a distance, and the sharpness of the sun's highlight near and
// far. The highlight widens as detail is filtered out, and its peak drops to keep the reflected light.
const FAR_SLOPE: f32 = 0.6;
const HIGHLIGHT_NEAR: f32 = 512.0;
const HIGHLIGHT_FAR: f32 = 160.0;


// Rain ripples: offsets of the second and third layers, and the reach of the ripples in metres. Each layer's clock is
// in `refractive.ripple_clocks`.
const RIPPLE_OFFSETS: vec4<f32> = vec4<f32>(0.5, 0.25, 0.31, 0.5);
const RIPPLE_REACH: f32 = 15.0;
// Roughness the rain's rings give the water, per unit of the tilt variance their filtering removed.
const RINGS_ROUGHNESS: f32 = 30.0;

// Strength of the refractive drops' own rings against the ripple map's. A ring stands alone where the map's layers
// overlap, so it is drawn stronger.
const RINGS_STRENGTH: f32 = 1.8;

// Waves of the refractive water at a pixel: the shift of what lies under them, as a share of the screen, the world
// normal, the height the parallax met, and the waves' tilt, which moves the colour's read.
struct RefractiveWaves {
  screen: vec2<f32>,
  normal: vec3<f32>,
  height: f32,
  tilt: vec2<f32>,
  // Share of the finer detail filtered out with distance, 0 to 1.
  far: f32,
  // Roughness from rain rings finer than a pixel, 0 to 1, from the tilt their filtering removed. It blurs the
  // reflection, as rain does to distant water.
  rain_rough: f32,
};

// Returns the waves' height for the parallax: the higher of two scrolls of the height map.
fn wave_height(coordinates: vec2<f32>) -> f32 {
  let at: vec2<f32> = coordinates * 0.35;
  let first: f32 = textureSampleLevel(height_map, texture_sampler, at + refractive.heights.xy, 0.0).r;
  let second: f32 = textureSampleLevel(height_map, texture_sampler, at - refractive.heights.zw, 0.0).b;

  return max(first, second);
}

// Steps along the eye's direction across the surface until the waves' height rises over it. Returns the coordinates
// where they meet, between the last two steps, and the height there.
fn march_parallax(start: vec2<f32>, step: vec2<f32>, share: f32) -> vec3<f32> {
  var at: vec2<f32> = start;
  var depth: f32 = 0.0;
  var height: f32 = 0.0;
  var last_height: f32 = 0.0;
  var sampled: f32 = 0.0;

  for (var taken: i32 = 0; taken <= i32(PARALLAX_STEPS); taken++) {
    last_height = height;
    at -= step;
    depth += share;
    sampled = wave_height(at);
    height = 1.0 - sampled;

    if (height <= depth) {
      break;
    }
  }

  let left: f32 = height - depth;
  let crossing: f32 = left - saturate(last_height - depth + share);
  // A single step onto a height of exactly 0 has no crossing, so it takes the step's end.
  let ratio: f32 = select(1.0, left / crossing, abs(crossing) > 1e-6);

  return vec3<f32>(mix(at, at + step, ratio), sampled);
}

// Returns one layer of rain ripples: each texel is a ring that spreads and fades on its own offset from `layer_clock`.
fn ripple_layer(ripple: vec4<f32>, layer_clock: f32) -> vec2<f32> {
  let clock: f32 = fract(ripple.w + layer_clock);
  let spread: f32 = clamp((clock - 1.0 + ripple.x) * RIPPLE_REACH, 0.0, 4.0);
  let factor: f32 = saturate(0.7 - clock) * ripple.x * sin(spread * 3.141592) * (1.0 - smoothstep(0.0, 4.0, spread));

  return (ripple.yz * 2.0 - 1.0) * factor * refractive.ripples;
}

// Returns three layers of rain ripples at the unscrolled `coordinates`, each with its own scroll, fading out over
// `RIPPLE_REACH` metres of the bottom's distance.
fn rain_ripples(coordinates: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, distance: f32) -> vec2<f32> {
  let second_scale: f32 = RIPPLE_LAYER_SCALES.x;
  let third_scale: f32 = RIPPLE_LAYER_SCALES.y;
  let first: vec4<f32> =
    textureSampleGrad(ripple_map, texture_sampler, coordinates + refractive.map_offsets[0].xy, dx, dy);
  let second: vec4<f32> = textureSampleGrad(ripple_map, texture_sampler,
    coordinates * second_scale + RIPPLE_OFFSETS.xy + refractive.map_offsets[0].zw, dx * second_scale,
    dy * second_scale);
  let third: vec4<f32> = textureSampleGrad(ripple_map, texture_sampler,
    coordinates * third_scale + RIPPLE_OFFSETS.zw + refractive.map_offsets[1].xy, dx * third_scale, dy * third_scale);
  let ripples: vec2<f32> = ripple_layer(first, refractive.ripple_clocks.x) +
    ripple_layer(second, refractive.ripple_clocks.y) + ripple_layer(third, refractive.ripple_clocks.z);

  return clamp(ripples * max(RIPPLE_REACH - distance, 0.0) * 0.0666, vec2<f32>(-1.0), vec2<f32>(1.0));
}

// Computes the waves at a fragment. The maps are read with the base coordinates' gradients, since the parallax's end
// point is not continuous between pixels.
fn refractive_waves(in: WaterVarying, bottom_distance: f32) -> RefractiveWaves {
  let wind: f32 = refractive.wind_strength;
  let base: vec2<f32> = vec2<f32>(in.world.x, -in.world.z) * WAVE_WORLD_SCALE * REFRACTIVE_TILING;
  // Axes of the coordinates laid onto the surface: the world's `x` and `-z`.
  let surface_normal: vec3<f32> = normalize(in.normal);
  let across: vec3<f32> = normalize(vec3<f32>(1.0, 0.0, 0.0) - surface_normal * surface_normal.x);
  let along: vec3<f32> = normalize(vec3<f32>(0.0, 0.0, -1.0) + surface_normal * surface_normal.z);
  let dx: vec2<f32> = dpdx(base);
  let dy: vec2<f32> = dpdy(base);
  // Unscrolled: each map read below adds its own scroll, wrapped by its repeat.
  var coordinates: vec2<f32> = base;
  var height: f32 = 0.0;
  let distance: f32 = -(camera.view * vec4<f32>(in.world, 1.0)).z;

  // The parallax takes more steps the closer the eye looks along the surface, and one past its distance.
  if (refractive.parallax_height > 0.0) {
    let to_eye: vec3<f32> = -camera_world_ray(in.world);
    let eye: vec3<f32> = normalize(vec3<f32>(
      dot(to_eye, across),
      dot(to_eye, along),
      dot(to_eye, surface_normal),
    ));
    let is_near: bool = distance < PARALLAX_DISTANCE;
    let share: f32 = select(1.0, 1.0 / mix(PARALLAX_STEPS, 1.0, abs(eye.z)), is_near);
    let lift: f32 = clamp(refractive.parallax_height * wind, 0.015, refractive.parallax_height);
    // Kept off 0, since a surface seen edge-on would have an infinite offset.
    let facing: f32 = select(-1.0, 1.0, eye.z >= 0.0) * max(abs(eye.z), 1e-3);
    let marched: vec3<f32> = march_parallax(base, share * eye.xy / facing * lift, share);

    coordinates = marched.xy;
    height = marched.z;
  }

  // Each layer's normal is turned back into the surface's axes and weighted, with the weight moving to the coarsest
  // layer with distance.
  let far: f32 = smoothstep(BROAD_NEAR, BROAD_FAR, distance);
  let weights: vec4<f32> = WAVE_WEIGHTS * vec4<f32>(1.0 - far * 0.8, 1.0 - far * 0.9, 1.0, 1.0 + far * 2.0);
  var slope: vec2<f32> = vec2<f32>(0.0);

  for (var layer: u32 = 0u; layer < 4u; layer++) {
    let turn: mat2x2<f32> = mat2x2<f32>(WAVE_TURN_COS[layer], WAVE_TURN_SIN[layer], -WAVE_TURN_SIN[layer],
      WAVE_TURN_COS[layer]);
    let tile: f32 = WAVE_TILES[layer];
    let pair: vec4<f32> = refractive.wave_layers[layer / 2u];
    let scrolled: vec2<f32> = select(pair.xy, pair.zw, (layer & 1u) == 1u);
    let texel: vec3<f32> = textureSampleGrad(wave_map, texture_sampler, turn * coordinates * tile + scrolled,
      turn * dx * tile, turn * dy * tile).rgb;

    slope += transpose(turn) * (texel.xy * 2.0 - 1.0) * weights[layer];
  }

  // Slopes flatten with distance, since the finest layers' contrast would only shimmer. The sun's highlight widens to
  // match (`shade_refractive`).
  slope *= mix(1.0, FAR_SLOPE, far) / dot(weights, vec4<f32>(1.0));

  // Patches, calm where the noise is low.
  let level: vec2<f32> = vec2<f32>(in.world.x, -in.world.z);
  let calm_noise: f32 =
    textureSampleLevel(perlin_map, texture_sampler, level * PATCH_SCALE + refractive.flow_scrolls.zw, 0.0).r;

  slope *= mix(1.0, mix(PATCH_CALM, 1.0, smoothstep(0.3, 0.7, calm_noise)), refractive.variation);

  let gust: vec2<f32> = textureSampleGrad(wind_map, texture_sampler,
    coordinates * GUST_SCALE + refractive.map_offsets[1].zw, dx * GUST_SCALE, dy * GUST_SCALE).rg;

  slope = mix(slope, gust * 2.0 - 1.0, 0.1 * wind);

  var ripples: vec2<f32> = vec2<f32>(0.0);
  var rain_rough: f32 = 0.0;

  // Rain ripples come from the refractive drops' own rings where those fall, and from the ripple map otherwise.
  if (refractive.rain > 0.0 && refractive.ripples > 0.0) {
    if (refractive.rings_tile > 0.0) {
      let to_world: vec2<f32> = vec2<f32>(1.0, -1.0) / (WAVE_WORLD_SCALE * REFRACTIVE_TILING);
      let rings: RainRings = read_rain_rings(rain_rings, texture_sampler,
        RainRingsSetup(refractive.rings_tile, refractive.rings_reach, refractive.rings_aim), camera.position.xz,
        in.world.xz, dx * to_world, dy * to_world);

      let ring_scale: f32 = refractive.ripples * RINGS_STRENGTH * refractive.rings_strength * rings.share;

      ripples = clamp(rings.tilt * vec2<f32>(1.0, -1.0) * ring_scale, vec2<f32>(-1.0), vec2<f32>(1.0));
      rain_rough = saturate(rings.variance * ring_scale * ring_scale * RINGS_ROUGHNESS);
    } else {
      ripples = rain_ripples(coordinates * RIPPLE_MAP_SCALE, dx * RIPPLE_MAP_SCALE, dy * RIPPLE_MAP_SCALE,
        bottom_distance);
    }
  }

  let screen: vec3<f32> = vec3<f32>(slope, 1.0);
  let average: vec3<f32> = vec3<f32>(slope + ripples, 1.0);

  var out: RefractiveWaves;

  // Strength scales with the wind and never drops below the calm's.
  let strength: vec2<f32> = clamp(WAVES_WINDY * wind, WAVES_CALM, WAVES_WINDY);

  out.screen = normalize(vec3<f32>(screen.xy * strength * refractive.refraction, screen.z)).xy + ripples;
  out.normal = normalize(across * average.x + along * average.y + surface_normal * average.z);
  out.height = height;
  out.tilt = screen.xy;
  out.far = far;
  out.rain_rough = rain_rough;

  return out;
}

// Scale of the normal's height for the sun's highlight.
const SPECULAR_NORMAL: f32 = 0.2;

// Second read of the water's colour, turned 37 degrees and tiled 0.382 times as finely, so the two repeats never align.
// A Perlin noise about 30 m across mixes it in, and bends the first read by `COLOUR_BEND`.
const COLOUR_TURN: mat2x2<f32> = mat2x2<f32>(0.798636, 0.601815, -0.601815, 0.798636);
const COLOUR_TILING: f32 = 0.382;
const COLOUR_NOISE: f32 = 0.035;
const COLOUR_BEND: vec2<f32> = vec2<f32>(1.3, -0.9);

// Fog of the water at which only its colour shows.
const REFRACTIVE_FOG_DEPTH: f32 = 2.0;

// Share of its colour the shallowest water keeps, and the sharpness of its edge at the shore, per metre of depth.
const SHALLOW_COLOUR: f32 = 0.3;
const SHORE_FADE: f32 = 40.0;

// Luminance weights the reflection greys towards as its vibrance falls.
const LUMINANCE: vec3<f32> = vec3<f32>(0.3, 0.38, 0.22);

@vertex
fn vs_water(@builtin(vertex_index) vertex_index: u32, @builtin(instance_index) instance_index: u32) -> WaterVarying {
  return water_vertex(vertex_index, instance_index, water);
}

// Returns the light gathered on the bottom: the lesser of two scrolls of the caustics map over the bottom's world
// position. It must be sampled before the fragment can be discarded.
fn refractive_caustics(bottom: vec3<f32>) -> vec3<f32> {
  let place: vec2<f32> = vec2<f32>(bottom.x, -bottom.z);
  let first: vec3<f32> = saturate(textureSample(caustics_map, texture_sampler,
    place * 0.19 + vec2<f32>(refractive.flow_scrolls.x, 0.0)).rgb - 0.1);
  let second: vec3<f32> = saturate(textureSample(caustics_map, texture_sampler,
    place * 0.11 + vec2<f32>(-refractive.flow_scrolls.y, 0.2)).rgb - 0.1);

  return min(first, second);
}

// Refractive water's pixel with the ray reconstruction guides: the waves' normal, the share of light it reflects, the
// sun's highlight included, the reflection's roughness, and the reflected ray's length.
struct RefractiveShaded {
  out: WaterOutput,
  normal: vec3<f32>,
  reflected_share: f32,
  roughness: f32,
  hit_distance: f32,
};

// Guide roughness of the water's reflection, calm and under the heaviest rain.
const GUIDE_ROUGHNESS_CALM: f32 = 0.05;
const GUIDE_ROUGHNESS_RAIN: f32 = 0.3;

@fragment
fn fs_water_refractive(in: WaterVarying) -> WaterOutput {
  return shade_refractive(in).out;
}

// Targets with the ray reconstruction guides. The water writes its own over the G-buffer's, since it draws after the
// guides pass.
struct GuidedOutput {
  @location(0) color: vec4<f32>,
  @location(1) distortion: vec4<f32>,
  @location(2) motion: vec2<f32>,
  @location(3) specular_albedo: vec4<f32>,
  @location(4) normals: vec4<f32>,
  @location(5) hit_distance: f32,
};

@fragment
fn fs_water_refractive_guided(in: WaterVarying) -> GuidedOutput {
  let shaded: RefractiveShaded = shade_refractive(in);
  var out: GuidedOutput;

  out.color = shaded.out.color;
  out.distortion = shaded.out.distortion;
  out.motion = shaded.out.motion;
  out.specular_albedo = vec4<f32>(vec3<f32>(shaded.reflected_share), 1.0);
  out.normals = vec4<f32>(shaded.normal, shaded.roughness);
  out.hit_distance = shaded.hit_distance;

  return out;
}

// Returns the length of the reflected ray from a view-space point of the water to its hit, from the distance along the
// view the reflection keeps (`mirrored_distance`). It is `RAY_GUIDE_FAR_HIT` for the sky or without a reflection.
fn reflected_ray_length(position: vec3<f32>, kept: f32) -> f32 {
  if (refractive.reflected < 0.5 || kept <= 0.0 || kept >= SKY_DISTANCE) {
    return RAY_GUIDE_FAR_HIT;
  }

  return clamp((kept / max(-position.z, 1e-4) - 1.0) * length(position), 0.0, RAY_GUIDE_FAR_HIT);
}

// Shades the refractive water's surface.
//
// It reads the scene under the water where the waves move it, clouds it into the water's colour by depth, and mixes the
// reflection over it by the cubed fresnel. The caustics on the bottom and the sun's highlight are added where the sun
// reaches, then the result is fogged and faded into the scene along the shallow edge.
fn shade_refractive(in: WaterVarying) -> RefractiveShaded {
  let size: vec2<f32> = camera.viewport.xy;
  let pixel: vec2<f32> = floor(in.clip.xy);
  // World position of the bottom under the fragment, or far below where only the sky is.
  let stored: f32 = textureLoad(depth_target, vec2<i32>(pixel), 0);
  let waves: RefractiveWaves =
    refractive_waves(in, select(scene_distance((pixel + 0.5) / size, depth_target), FAR_BEHIND, stored <= 0.0));
  let ndc: vec2<f32> = vec2<f32>(in.clip.x / size.x * 2.0 - 1.0, 1.0 - in.clip.y / size.y * 2.0);
  let bottom: vec3<f32> = select(camera_unproject(ndc, stored), in.world - vec3<f32>(0.0, FAR_BEHIND, 0.0), stored <= 0.0);
  let gathered: vec3<f32> = refractive_caustics(bottom);
  let fragment: WaterFragment = read_water(in, water, lighting, depth_target, nearest_water);
  let moved: vec2<f32> = clamp(pixel + waves.screen * size, vec2<f32>(0.0), size - 1.0);
  let moved_stored: f32 = textureLoad(depth_target, vec2<i32>(moved), 0);
  let moved_behind: f32 = select(-camera_view_position(moved, moved_stored).z, FAR_BEHIND, moved_stored <= 0.0);
  // A moved read is refused where it lands on the sky or on something nearer than the water.
  let refracted: vec2<f32> = select(pixel, moved, moved_stored > 0.0 && moved_behind > -fragment.position.z);
  // The water is mixed as the engine's display shows it. Its colour, caustics, highlight and fog are pictures painted
  // for that display; the scene behind and the reflection are light, converted by `picture_from_display`. The result
  // enters the scene through the frame's display.
  let screen: vec3<f32> =
    picture_from_display(scene_shown(textureLoad(water_scene, vec2<i32>(refracted), 0).rgb), lighting.display);
  // Vertical depth of the water over its bottom.
  let water_depth: f32 = in.world.y - bottom.y;
  // Water the eye looks through to the bottom, never less than the vertical depth, so shallow water seen at a slant
  // clouds as deep water does. The waves' height raises the fog a little.
  let path: f32 = max(water_depth, min(distance(bottom, in.world), FAR_BEHIND));
  let water_fog: f32 = exp(min(path + waves.height * 0.1, 16.0)) - 1.0;
  // Clear in the shallows and coloured where deep. Even the shallowest water keeps a share of its colour, as murky
  // water does.
  let clear: f32 = saturate((water_fog - REFRACTIVE_FOG_DEPTH) / (-refractive.turbidity - REFRACTIVE_FOG_DEPTH)) *
    (1.0 - SHALLOW_COLOUR);
  let colour: vec3<f32> = mix(untextured_color(surfaces[in.surface].color), refractive_colour(in, waves.tilt),
    camera.switches.x) * fragment.light;
  let turbid: vec3<f32> = mix(colour, screen, clear * clear * (3.0 - 2.0 * clear));
  let reflected: vec3<f32> = reflect(fragment.to_point, waves.normal);
  let fresnel: f32 = pow(saturate(dot(reflected, fragment.to_point)), 3.0);
  let reflection: vec3<f32> = refractive_reflection(waves, reflected, in.world, (pixel + 0.5) / size);
  // The sun's share comes from the shadow its pass found on the bottom. The shader pack this is ported from reads the
  // sum of the lights, which lets any lamp draw the sun's highlight and caustics, even underground.
  let sunlit: f32 = textureLoad(sun_seen, vec2<i32>(refracted), 0).x;
  let sun: f32 = dot(sun_shown(lighting), vec3<f32>(0.5));
  // Caustics fade as the water clouds.
  let gathering: f32 = 1.0 - smoothstep(0.0, REFRACTIVE_FOG_DEPTH + 0.5, water_fog);
  let caustics: vec3<f32> = gathered * sunlit * smoothstep(0.3, 1.0, sun) * refractive.caustics * gathering *
    saturate(water_fog * 3.0);
  // World direction the sunlight travels in.
  let rotation: mat3x3<f32> = transpose(mat3x3<f32>(camera.view[0].xyz, camera.view[1].xyz, camera.view[2].xyz));
  let sunlight: vec3<f32> = -(rotation * lighting.to_sun.xyz);
  let flattened: vec3<f32> = normalize(vec3<f32>(waves.normal.x, waves.normal.y * SPECULAR_NORMAL, waves.normal.z));
  let sharpness: f32 = mix(HIGHLIGHT_NEAR, HIGHLIGHT_FAR, waves.far);
  let highlight: vec3<f32> = sun_shown(lighting) * pow(abs(dot(normalize(fragment.to_point + sunlight), flattened)), sharpness) *
    (sharpness + 8.0) / (HIGHLIGHT_NEAR + 8.0) * saturate(sun) * refractive.specular * sunlit;
  let seen: f32 = 1.0 - fragment.fog;
  let lit: vec3<f32> = mix(turbid, reflection, saturate(fresnel * refractive.reflectivity)) + caustics + highlight;
  let fogged: vec3<f32> = mix(fog_shown_toward(lighting, normalize(in.world - camera.position.xyz)), lit, seen);
  let border: f32 = smoothstep(0.0, max(refractive.soft_border, 1e-4), path + fresnel);
  let shown: vec3<f32> = mix(screen, fogged, border * seen * seen);
  var shaded: RefractiveShaded;

  shaded.out.color = vec4<f32>(
    scene_from_shown(picture_for_display(select(fragment.base.rgb, shown, lighting.params.y > 0.5), lighting.display)),
    saturate(water_depth * SHORE_FADE),
  );
  // No distortion, since the water already refracts the scene above, before the temporal resolve. The distortion target
  // is read after the resolve against the drawn-size depth, which would flicker as a dotted outline around every blade
  // over the water.
  shaded.out.distortion = vec4<f32>(0.0);
  shaded.out.motion = camera_motion(in.world, in.previous);
  shaded.normal = waves.normal;
  // The fresnel does not weigh the sun's highlight, so the share grows with the highlight's part of the light. With the
  // fresnel alone, ray reconstruction's model D takes a glint for far more light than the water reflects and holds it
  // long after the sun has moved.
  let glinted: f32 = dot(highlight, LUMINANCE) / max(dot(lit, LUMINANCE), 1e-4);
  shaded.reflected_share = mix(saturate(fresnel * refractive.reflectivity), 1.0, glinted) * seen * border * seen * seen;
  shaded.roughness = mix(GUIDE_ROUGHNESS_CALM, GUIDE_ROUGHNESS_RAIN, waves.rain_rough);
  // The reflection's distance is read at the texel nearest the waves' offset, or at the pixel's own where that is not
  // water. A linear read beside a reed would mix in 0 as a nearer hit.
  let clear_size: vec2<f32> = vec2<f32>(textureDimensions(reflection_clear));
  let own: vec2<f32> = (pixel + 0.5) / size;
  let moved_kept: f32 =
    textureLoad(reflection_clear, vec2<i32>(min(saturate(own + waves.screen) * clear_size, clear_size - 1.0)), 0).a;
  let own_kept: f32 = textureLoad(reflection_clear, vec2<i32>(min(own * clear_size, clear_size - 1.0)), 0).a;

  shaded.hit_distance = reflected_ray_length(fragment.position, select(own_kept, moved_kept, moved_kept > 0.0));

  return shaded;
}

// Returns the water's colour, read over the level at ten metres a repeat and moved by the waves' tilt. The variation
// mixes in a second, turned read by a noise to hide the repeat.
fn refractive_colour(in: WaterVarying, tilt: vec2<f32>) -> vec3<f32> {
  let level: vec2<f32> = vec2<f32>(in.world.x, -in.world.z);
  let slot: u32 = surfaces[in.surface].textures[SLOT_BASE];
  let noise: f32 = textureSample(perlin_map, texture_sampler, level * COLOUR_NOISE).r;
  // The noise also bends the first read, by up to about half a repeat.
  let bent: vec2<f32> = (noise - 0.5) * COLOUR_BEND * refractive.variation;
  let first: vec3<f32> = sample_slot_implicit(slot, level * 0.1 + tilt + bent).rgb;
  let second: vec3<f32> = sample_slot_implicit(slot, COLOUR_TURN * level * (0.1 * COLOUR_TILING) + tilt).rgb;

  return mix(first, second, saturate(noise) * refractive.variation);
}

// Returns what the water reflects, as the picture the frame's display shows: this frame's reflection, its blurred and
// clear versions mixed by a noise over the level and greyed by the vibrance. Without a reflection it is the sky's
// picture.
fn refractive_reflection(waves: RefractiveWaves, reflected: vec3<f32>, world: vec3<f32>, uv: vec2<f32>) -> vec3<f32> {
  if (refractive.reflected < 0.5) {
    return reflected_sky(reflected, lighting, sky_cube_0, sky_cube_1, sky_clamp) * water.reflection;
  }

  // The blurred reflection is read at twice the waves' offset. Only water texels are read, and where the offset leaves
  // the water, the pixel's own place is.
  let moved_blurred: vec4<f32> = read_water_reflection(reflection_blurred, saturate(uv + waves.screen * 2.0));
  let moved_clear: vec4<f32> = read_water_reflection(reflection_clear, saturate(uv + waves.screen));
  let blurred: vec3<f32> = select(textureSampleLevel(reflection_blurred, sky_clamp, uv, 0.0).rgb, moved_blurred.rgb,
    moved_blurred.a > 0.0);
  let clear: vec3<f32> =
    select(textureSampleLevel(reflection_clear, sky_clamp, uv, 0.0).rgb, moved_clear.rgb, moved_clear.a > 0.0);
  let level: vec2<f32> = vec2<f32>(world.x, -world.z) + waves.normal.xy * 100.0;
  let noise: f32 = textureSampleLevel(perlin_map, texture_sampler, level * 0.02, 0.0).r;
  // Rain roughness replaces the clear reflection with the blurred one.
  let mixed: vec3<f32> = mix(blurred, clear, saturate(noise * refractive.blur_noise) * (1.0 - waves.rain_rough));

  return picture_from_display(mix(vec3<f32>(dot(mixed, LUMINANCE)), mixed, refractive.vibrance), lighting.display);
}
