#import "common/lighting"
#import "common/sky_harmonics"
#import "common/sky_box"
#import "common/srgb"

// The engine's `hmodel` and `combine_1`, for every pass that lights a surface as the deferred frame does. The
// irradiance cubes and the material table are arguments, so each pass binds its own.

// Reads the material table's lighting at its three coordinates.
fn material_lookup(table: texture_3d<f32>, table_sampler: sampler, x: f32, y: f32, slice: f32) -> vec4<f32> {
  return textureSampleLevel(table, table_sampler, vec3<f32>(x, y, slice), 0.0);
}

// Returns the hemisphere's light under linear lighting, without the light's scale, from its colour and the cubes'
// value.
//
// At the physical levels (`gain` zero) the cubes are decoded and the colour gives its hue (`srgb_light`). At the
// authored levels, where the diffuse is summed, it is the engine's own square with its hue decoded per channel, in the
// engine's units for `authored_diffuse` to raise; `gain` is the lights' gain.
fn physical_hemisphere(colour: vec3<f32>, irradiance: vec3<f32>, gain: f32) -> vec3<f32> {
  let engine: vec3<f32> = colour * irradiance / max(gain, 1e-6);

  return select(srgb_light(colour) * srgb_decoded(irradiance), srgb_light(engine * engine) * gain, gain > 0.0);
}

// Returns `env_color * lerp(env_s0, env_s1, w)` along a world direction, squared as in `hmodel`. The sky's harmonics
// are levelled to this authored hemisphere (`levelled_lighting`). The cubes take the engine's coordinate, whose `z` is
// the renderer's negated.
fn authored_hemisphere(state: Lighting, cube_0: texture_cube<f32>, cube_1: texture_cube<f32>, cube_sampler: sampler,
  direction: vec3<f32>) -> vec3<f32> {
  let lookup: vec3<f32> = cube_lookup(direction);
  let cubes: vec3<f32> = mix(
    textureSampleLevel(cube_0, cube_sampler, lookup, 0.0).rgb,
    textureSampleLevel(cube_1, cube_sampler, lookup, 0.0).rgb,
    state.sky.w,
  );

  return authored_hemisphere_of(state, mix(state.sky_irradiance.rgb, cubes, state.sky_irradiance.w));
}

// Returns the authored hemisphere for an irradiance from the weather's cubes, or from the lighting's stand-in for them.
fn authored_hemisphere_of(state: Lighting, irradiance: vec3<f32>) -> vec3<f32> {
  let environment: vec3<f32> = state.environment.rgb * irradiance;

  // The engine's square stands in for decoding the product, which linear lighting decodes instead
  // (`physical_hemisphere`). The anchored levels (`environment.w`) keep the square, since their irradiance pass anchors
  // the sky's harmonics by it.
  if (is_lighting_physical(state) && !is_light_anchored(state)) {
    return physical_hemisphere(state.environment.rgb, irradiance, state.summed_light.x) * light_scale(state);
  }

  return environment * environment * light_scale(state);
}

// Returns the hemisphere from the weather's cubes that lights a surface or that it reflects. At the anchored levels it
// is anchored over the ambient, as the harmonics, the sun and the lamps are (`anchored_light`), because the engine's
// square is a display value and not linear light.
fn hemisphere_environment(state: Lighting, cube_0: texture_cube<f32>, cube_1: texture_cube<f32>, cube_sampler: sampler,
  direction: vec3<f32>) -> vec3<f32> {
  return anchored_hemisphere(state, authored_hemisphere(state, cube_0, cube_1, cube_sampler, direction));
}

// Returns an authored hemisphere at the light's level: anchored over the ambient at the anchored levels, unchanged
// elsewhere.
fn anchored_hemisphere(state: Lighting, authored: vec3<f32>) -> vec3<f32> {
  if (!is_light_anchored(state)) {
    return authored;
  }

  // The ambient is anchored over nothing, so its display value is its encoding.
  let scale: f32 = max(light_scale(state), 1e-12);

  return anchored_light(authored / scale, srgb_encoded(state.ambient.rgb / scale)) * scale;
}

// Returns the material's terms for a light, as in `plight_infinity` and `plight_local`: the diffuse in `x`, the
// specular in `y`. The table is read by the cosines of the light and of the half vector to the normal. `to_light`,
// `normal` and `view_ray` share a space.
fn light_terms(table: texture_3d<f32>, table_sampler: sampler, to_light: vec3<f32>, normal: vec3<f32>,
  view_ray: vec3<f32>, slice: f32) -> vec4<f32> {
  let half_way: vec3<f32> = normalize(to_light - view_ray);

  return material_lookup(table, table_sampler, dot(to_light, normal), dot(half_way, normal), slice);
}

// Returns a light's terms at a surface the frame's own passes do not light, such as a traced hit or a translucent
// surface.
//
// They are the material table's (`light_terms`), except that at the anchored levels the diffuse is Lambert's cosine, as
// in the sun and lights passes there (`fs_sun_split`, `fs_lights_split`), so a mirrored surface matches the surface
// itself. The specular stays the table's: a traced hit has no gloss to weigh it by, and a translucent surface's gloss
// joins it in `hmodel`.
fn surface_light_terms(state: Lighting, table: texture_3d<f32>, table_sampler: sampler, to_light: vec3<f32>,
  normal: vec3<f32>, view_ray: vec3<f32>, slice: f32) -> vec4<f32> {
  let terms: vec4<f32> = light_terms(table, table_sampler, to_light, normal, view_ray, slice);

  return select(terms, vec4<f32>(saturate(dot(normal, to_light)), terms.yzw), is_light_anchored(state));
}

// Returns the sun's light as in `plight_infinity`, from a view space normal and point: its colour by the diffuse term
// in `rgb`, its specular weight by the specular term in `a` (`surface_light_terms`).
fn sun_light(state: Lighting, table: texture_3d<f32>, table_sampler: sampler, normal: vec3<f32>, position: vec3<f32>,
  slice: f32) -> vec4<f32> {
  let terms: vec4<f32> =
    surface_light_terms(state, table, table_sampler, state.to_sun.xyz, normal, normalize(position), slice);

  return vec4<f32>(state.sun.rgb * terms.x, state.sun.w * terms.y);
}

// Returns the direction in which `hmodel` reads the environment for a reflected one. Vanilla lifts it; the extended
// engine projects it on the cube's faces and remaps `y` except on the top face.
fn hmodel_reflection_lookup(state: Lighting, reflected: vec3<f32>) -> vec3<f32> {
  let on_faces: vec3<f32> = reflected / max(max(abs(reflected.x), abs(reflected.y)), abs(reflected.z));

  return select(
    vec3<f32>(reflected.x, reflected.y * 2.0 - 1.0, reflected.z),
    vec3<f32>(on_faces.x, select(on_faces.y, on_faces.y * 2.0 - 1.0, on_faces.y < 0.999), on_faces.z),
    state.engine.x > 0.5,
  );
}

// Returns the diffuse light a surface takes. At the authored levels it is summed in the engine's units and decoded
// once, as the engine's display shows it (`LightingUniform::summed_light`); elsewhere it is unchanged.
//
// The engine adds its lights in display values, and the display raises the sum to its power, so lights summed as linear
// light would lose contrast. With the exact power, the decoded albedo times the decoded sum equals the engine's product
// decoded. Only the luminance takes the power; the hue stays as decoded.
fn authored_diffuse(state: Lighting, light: vec3<f32>) -> vec3<f32> {
  let gain: f32 = state.summed_light.x;

  if (gain <= 0.0) {
    return light;
  }

  let summed: f32 = luminance(light) / (light_scale(state) * gain);

  return light * pow(max(summed, 0.0), SRGB_DISPLAY_POWER - 1.0) / gain;
}

// Share of the sun's colour a sphere takes over its whole surface: the mean over every direction of Lambert's cosine,
// clamped at the half facing away.
const SUN_MEAN_FACING: f32 = 0.25;

// Share by which a light on matter in the air turns to its own grey (`air_greyed`).
const AIR_GREY: f32 = 0.75;

// Returns a light as matter in the air shows it, mostly grey. The weather's hemisphere is tinted for the land, so smoke
// or drops taking the whole tint would stand out against the sky behind them.
fn air_greyed(light: vec3<f32>) -> vec3<f32> {
  return mix(light, vec3<f32>(luminance(light)), AIR_GREY);
}

// Returns the diffuse light under linear lighting on matter with no facing, such as smoke, dust, or a leaf or a drop in
// the air. Its albedo times this is what it shows.
//
// It sums the sky's light on level ground and the flat ambient, greyed (`air_greyed`), with the sun's colour by a
// sphere's mean cosine and its shadow's share `sunlit`, as the light's level sums them (`authored_diffuse`). Under the
// engine's light the hemisphere is the lighting's stand-in, so no cubes need binding. The whole sky counts even under a
// roof, since nothing bakes its visibility in the air, and the local lights are left out.
fn unfacing_light(state: Lighting, sunlit: f32) -> vec3<f32> {
  var sky: vec3<f32>;

  if (is_lighting_physical(state)) {
    sky = sky_irradiance_at(state, vec3<f32>(0.0, 1.0, 0.0));
  } else {
    sky = authored_hemisphere_of(state, state.sky_irradiance.rgb);
  }

  let even: vec3<f32> = air_greyed(sky + state.ambient.rgb);

  return authored_diffuse(state, even + state.sun.rgb * SUN_MEAN_FACING * sunlit);
}

// Adds the lights' specular to the diffuse `lit` in display values, as the engine does before its display decodes the
// sum.
//
// `glossed` is the specular and `light` the lights' colour, both written at `scale` times `gain`, which is taken off
// here. With `is_tinted`, as in the extended engine, the colour tints the specular.
fn summed_specular(lit: vec3<f32>, light: vec3<f32>, glossed: f32, scale: f32, gain: f32,
  is_tinted: bool) -> vec3<f32> {
  let unit: f32 = scale * gain;
  let tint: vec3<f32> = select(vec3<f32>(1.0), srgb_light_authored(light / unit), is_tinted);

  return srgb_decoded(srgb_encoded(max(lit, vec3<f32>(0.0)) / scale) + tint * glossed / unit) * scale;
}

// Result of `hmodel` and `combine_1` in two parts, so screen-space reflections can replace the reflected one: the
// surface without its reflection, and the environment it reflects with its weight. `hmodel` is
// `base + environment * weight`.
struct HmodelTerms {
  base: vec3<f32>,
  environment: vec3<f32>,
  weight: vec3<f32>,
  // Lit albedo alone, without the specular.
  lit: vec3<f32>,
};

// Returns the gloss that weighs a reflection. Vanilla uses its own gloss. The extended engine has none while dry and a
// sheen in rain, brightest where the hemisphere lights least.
fn hmodel_gloss_weight(state: Lighting, gloss: f32, hemisphere: f32) -> f32 {
  let rain: f32 = state.engine.y;

  return select(gloss, (gloss + rain * 0.25) * (1.0 - hemisphere) * (rain * 30.0), state.engine.x > 0.5);
}

// Returns the environment a surface reflects along a world direction, as `hmodel` looks it up.
fn hmodel_reflected_environment(state: Lighting, cube_0: texture_cube<f32>, cube_1: texture_cube<f32>,
  cube_sampler: sampler, reflected: vec3<f32>) -> vec3<f32> {
  return hemisphere_environment(state, cube_0, cube_1, cube_sampler, hmodel_reflection_lookup(state, reflected));
}

// Returns `hmodel`'s terms: the hemisphere and ambient, times the occlusion `visible` as `combine_1` applies `occ`,
// added to the accumulated lights, with the environment's reflection apart.
//
// Vanilla adds every reflection white. The extended engine tints the lights' by their colour and the hemisphere's by
// the lit albedo. Directions are in world space, and `albedo` carries the gloss in alpha.
fn hmodel_terms(state: Lighting, table: texture_3d<f32>, table_sampler: sampler, cube_0: texture_cube<f32>,
  cube_1: texture_cube<f32>, cube_sampler: sampler, albedo: vec4<f32>, light: vec4<f32>, normal_world: vec3<f32>,
  to_point_world: vec3<f32>, slice: f32, occlusion: f32, visible: vec3<f32>) -> HmodelTerms {
  let reflected: vec3<f32> = reflect(to_point_world, normal_world);
  let gloss: f32 = albedo.a;
  // Read by occlusion and by how far the reflection turns from the view.
  let hemisphere: vec4<f32> = material_lookup(table, table_sampler, occlusion, 0.5 + 0.5 * dot(reflected, to_point_world),
    slice);
  // Light of the hemisphere: the weather's cubes, or under linear lighting the sky's own irradiance with the baked
  // hemisphere as its visibility. The physical light levels leave out the flat ambient (`LightingUniform`).
  var sky: vec3<f32>;

  if (is_lighting_physical(state)) {
    sky = sky_irradiance_at(state, normal_world);
  } else {
    sky = hemisphere_environment(state, cube_0, cube_1, cube_sampler, normal_world);
  }
  let hemisphere_diffuse: vec3<f32> = (sky * hemisphere.x + state.ambient.rgb) * visible;
  let is_extended: bool = state.engine.x > 0.5;
  let weight: vec3<f32> = hemisphere.y * hmodel_gloss_weight(state, gloss, hemisphere.x) * visible;
  let environment: vec3<f32> = hmodel_reflected_environment(state, cube_0, cube_1, cube_sampler, reflected);
  // `C = D * light`: the lit albedo, and the gloss times the lights' specular.
  let lit: vec3<f32> = albedo.rgb * authored_diffuse(state, light.rgb + hemisphere_diffuse);
  let glossed: f32 = gloss * light.a;

  // At the authored levels the lights' specular joins the diffuse in the engine's display values (`to_light_specular`)
  // and is decoded once with it. Added as light, a dim moon's broad lobe would be hundreds of times the engine's.
  if (is_light_summed(state)) {
    let scale: f32 = light_scale(state);
    let base: vec3<f32> = summed_specular(lit, light.rgb, glossed, scale, state.summed_light.x, is_extended);

    return HmodelTerms(base, environment, select(weight, weight * lit / scale, is_extended), lit);
  }

  // The extended engine's tint multiplies light by light, so the lit albedo has the light's scale taken off. Under
  // linear lighting the lights' colour gives the reflection only its hue and the specular its strength, so it follows
  // the light as the diffuse does.
  if (is_extended) {
    let unscaled: vec3<f32> = lit / light_scale(state);
    let tint: vec3<f32> = select(light.rgb, light.rgb / max(dot(light.rgb, vec3<f32>(1.0 / 3.0)), 1e-12),
      is_lighting_physical(state));

    return HmodelTerms(lit + tint * glossed, environment, weight * unscaled, lit);
  }

  return HmodelTerms(lit + glossed, environment, weight, lit);
}

// Returns the whole result of `hmodel` and `combine_1`.
fn hmodel(state: Lighting, table: texture_3d<f32>, table_sampler: sampler, cube_0: texture_cube<f32>,
  cube_1: texture_cube<f32>, cube_sampler: sampler, albedo: vec4<f32>, light: vec4<f32>, normal_world: vec3<f32>,
  to_point_world: vec3<f32>, slice: f32, occlusion: f32, visible: vec3<f32>) -> vec3<f32> {
  let terms: HmodelTerms = hmodel_terms(state, table, table_sampler, cube_0, cube_1, cube_sampler, albedo, light,
    normal_world, to_point_world, slice, occlusion, visible);

  return terms.base + terms.environment * terms.weight;
}
