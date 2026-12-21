#import "common/lighting"
#import "common/sky_harmonics"
#import "common/sky_box"
#import "common/srgb"

// The engine's `hmodel` and `combine_1`, for every pass that lights a surface as the deferred frame does. The
// irradiance cubes and the material table come in as arguments, so each pass binds them where it likes.

// The material table's lighting at its three coordinates.
fn material_lookup(table: texture_3d<f32>, table_sampler: sampler, x: f32, y: f32, slice: f32) -> vec4<f32> {
  return textureSampleLevel(table, table_sampler, vec3<f32>(x, y, slice), 0.0);
}

// The hemisphere's light under linear lighting, without the light's scale, from its colour (by the lights' `gain`
// where the diffuse is summed) and the cubes' value: at the physical levels the cubes decoded and the colour's hue
// (`srgb_light`); at the authored levels the engine's own square, its hue decoded per channel as the display decodes
// it, its strength the engine's units for `authored_diffuse` to raise.
fn physical_hemisphere(colour: vec3<f32>, irradiance: vec3<f32>, gain: f32) -> vec3<f32> {
  let engine: vec3<f32> = colour * irradiance / max(gain, 1e-6);

  return select(srgb_light(colour) * srgb_decoded(irradiance), srgb_light(engine * engine) * gain, gain > 0.0);
}

// `env_color * lerp(env_s0, env_s1, w)` along a world direction, squared as `hmodel` squares it: the authored
// hemisphere the sky's harmonics are levelled to (`SkyHarmonics::at_level`). The cubes take the engine's coordinate,
// whose `z` is the renderer's negated.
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

// The authored hemisphere (`authored_hemisphere`) of what the weather's cubes give, or the lighting's stand-in for it.
fn authored_hemisphere_of(state: Lighting, irradiance: vec3<f32>) -> vec3<f32> {
  let environment: vec3<f32> = state.environment.rgb * irradiance;

  // The engine's square stands in for decoding the product; linear lighting decodes it (`physical_hemisphere`). The
  // anchored levels (`environment.w`) keep the engine's own square, which their irradiance pass reads to anchor the
  // sky's harmonics by.
  if (is_lighting_physical(state) && !is_light_anchored(state)) {
    return physical_hemisphere(state.environment.rgb, irradiance, state.summed_light.x) * light_scale(state);
  }

  return environment * environment * light_scale(state);
}

// The hemisphere a surface is lit by or reflects from the weather's cubes, the lighting's stand-in until the sky is
// first projected and the engine's reflections' environment: the authored hemisphere, at the anchored levels anchored
// over the ambient as the harmonics, the sun and the lamps are (`anchored_light`); left the engine's square, it lit and
// reflected at the engine's display values as linear light.
fn hemisphere_environment(state: Lighting, cube_0: texture_cube<f32>, cube_1: texture_cube<f32>, cube_sampler: sampler,
  direction: vec3<f32>) -> vec3<f32> {
  return anchored_hemisphere(state, authored_hemisphere(state, cube_0, cube_1, cube_sampler, direction));
}

// An authored hemisphere as the light's level takes it: anchored over the ambient at the anchored levels, as it is
// elsewhere.
fn anchored_hemisphere(state: Lighting, authored: vec3<f32>) -> vec3<f32> {
  if (!is_light_anchored(state)) {
    return authored;
  }

  // The ambient is held anchored over nothing, its display value its encode.
  let scale: f32 = max(light_scale(state), 1e-12);

  return anchored_light(authored / scale, srgb_encoded(state.ambient.rgb / scale)) * scale;
}

// The material's terms for a light towards `to_light` at a normal, seen along `view_ray`, all three in one space, as
// `plight_infinity` and `plight_local` read them: the table looked up by the light's angle to the normal and the
// halfway vector's, the diffuse in `x`, the specular in `y`.
fn light_terms(table: texture_3d<f32>, table_sampler: sampler, to_light: vec3<f32>, normal: vec3<f32>,
  view_ray: vec3<f32>, slice: f32) -> vec4<f32> {
  let half_way: vec3<f32> = normalize(to_light - view_ray);

  return material_lookup(table, table_sampler, dot(to_light, normal), dot(half_way, normal), slice);
}

// A light's terms at a surface the frame's own passes do not light (a traced hit, a translucent surface), as they would
// light it under the lighting `state`: the material table's (`light_terms`), but at the anchored levels Lambert's
// cosine for the diffuse, as the sun and lights passes light the frame there (`fs_sun_split`, `fs_lights_split`), so a
// bank the water mirrors is lit by the curve the bank itself is. The specular stays the table's: a traced hit takes no
// gloss to weigh it by, and a translucent surface's gloss joins it through `hmodel` as at every level.
fn surface_light_terms(state: Lighting, table: texture_3d<f32>, table_sampler: sampler, to_light: vec3<f32>,
  normal: vec3<f32>, view_ray: vec3<f32>, slice: f32) -> vec4<f32> {
  let terms: vec4<f32> = light_terms(table, table_sampler, to_light, normal, view_ray, slice);

  return select(terms, vec4<f32>(saturate(dot(normal, to_light)), terms.yzw), is_light_anchored(state));
}

// `plight_infinity` for the sun: its colour by the diffuse term, its specular weight by the specular, at a view space
// normal and point (`surface_light_terms`).
fn sun_light(state: Lighting, table: texture_3d<f32>, table_sampler: sampler, normal: vec3<f32>, position: vec3<f32>,
  slice: f32) -> vec4<f32> {
  let terms: vec4<f32> =
    surface_light_terms(state, table, table_sampler, state.to_sun.xyz, normal, normalize(position), slice);

  return vec4<f32>(state.sun.rgb * terms.x, state.sun.w * terms.y);
}

// The direction `hmodel` reads the environment along for a reflected one: vanilla's lifted, the extended engine's on
// the cube's faces, remapped short of the top one.
fn hmodel_reflection_lookup(state: Lighting, reflected: vec3<f32>) -> vec3<f32> {
  let on_faces: vec3<f32> = reflected / max(max(abs(reflected.x), abs(reflected.y)), abs(reflected.z));

  return select(
    vec3<f32>(reflected.x, reflected.y * 2.0 - 1.0, reflected.z),
    vec3<f32>(on_faces.x, select(on_faces.y, on_faces.y * 2.0 - 1.0, on_faces.y < 0.999), on_faces.z),
    state.engine.x > 0.5,
  );
}

// The diffuse light a surface takes at the authored levels: summed in the engine's units and decoded once, as the
// engine's display shows it (`LightingUniform::summed_light`). The engine adds its lights in display values and the
// display raises their sum to its power, so its sunlit ground stands that power over its shade, where summed as linear
// light the two would stand the power's root apart. With the power exact, the decoded albedo times the decoded sum is
// the engine's product decoded. The sum keeps its decoded hue; only its luminance takes the power. Elsewhere the light
// as it is.
fn authored_diffuse(state: Lighting, light: vec3<f32>) -> vec3<f32> {
  let gain: f32 = state.summed_light.x;

  if (gain <= 0.0) {
    return light;
  }

  let summed: f32 = luminance(light) / (light_scale(state) * gain);

  return light * pow(max(summed, 0.0), SRGB_DISPLAY_POWER - 1.0) / gain;
}

// The share of the sun's colour a sphere takes over its whole surface: the mean of Lambert's cosine, clamped at the
// half facing away, over every direction.
const SUN_MEAN_FACING: f32 = 0.25;

// How far a light on matter in the air goes towards its own grey (`air_greyed`).
const AIR_GREY: f32 = 0.75;

// A light as matter in the air shows it, mostly grey: the weather's hemisphere is tinted for the land (a storm's is
// brown under a grey sky), and a puff wearing that tint whole stands orange against the sky it hangs before; and clear
// water takes little of a light's colour, so a pink dawn does not turn every drop pink.
fn air_greyed(light: vec3<f32>) -> vec3<f32> {
  return mix(light, vec3<f32>(luminance(light)), AIR_GREY);
}

// The diffuse light under linear lighting on matter with no facing (smoke, dust, a leaf or a drop in the air), which
// times its albedo is what it shows, of the lights `hmodel` lights a surface by and in their units: the sky's as level
// ground under it takes it and the flat ambient, greyed (`air_greyed`), and the sun's colour by a sphere's mean cosine
// where it reaches (`sunlit`, its shadow's share), summed as the light's level sums them (`authored_diffuse`), so it
// stands in the same proportion to the ground by day and by night. Before the sky is projected the hemisphere is the
// lighting's stand-in, as a surface's is before its cubes are up, so nothing lit by this binds the cubes. Nothing bakes
// how much of the sky reaches a point in the air, so it takes the whole sky, under a roof too; the local lights do not
// reach it, as they do not the translucent surfaces.
fn unfacing_light(state: Lighting, sunlit: f32) -> vec3<f32> {
  var sky: vec3<f32>;

  if (is_sky_irradiance(state)) {
    sky = sky_irradiance_at(state, vec3<f32>(0.0, 1.0, 0.0));
  } else {
    sky = anchored_hemisphere(state, authored_hemisphere_of(state, state.sky_irradiance.rgb));
  }

  let even: vec3<f32> = air_greyed(sky + state.ambient.rgb);

  return authored_diffuse(state, even + state.sun.rgb * SUN_MEAN_FACING * sunlit);
}

// The lights' specular joined to the diffuse `lit` in display values, as the engine adds them before its display
// decodes the sum: the specular `glossed` and the lights' colour `light` written at `scale` by the lights' `gain`,
// taken back to the engine's units, the specular tinted by the colour as the engine bound it where the extended engine
// tints it (`is_tinted`).
fn summed_specular(lit: vec3<f32>, light: vec3<f32>, glossed: f32, scale: f32, gain: f32,
  is_tinted: bool) -> vec3<f32> {
  let unit: f32 = scale * gain;
  let tint: vec3<f32> = select(vec3<f32>(1.0), srgb_light_authored(light / unit), is_tinted);

  return srgb_decoded(srgb_encoded(max(lit, vec3<f32>(0.0)) / scale) + tint * glossed / unit) * scale;
}

// `hmodel` and `combine_1` in two parts: what the surface shows without its reflection of the environment, the
// environment it reflects, and what that is weighed by; their sum is `hmodel`. The screen-space reflections put their
// own specular in place of the reflected part.
struct HmodelTerms {
  base: vec3<f32>,
  environment: vec3<f32>,
  weight: vec3<f32>,
  // The lit albedo alone, what the surface shows of the light that reaches it.
  lit: vec3<f32>,
};

// The gloss a reflection is weighed by: vanilla's own; the extended engine's none while dry, a sheen as it pours,
// brightest where the hemisphere lights least.
fn hmodel_gloss_weight(state: Lighting, gloss: f32, hemisphere: f32) -> f32 {
  let rain: f32 = state.engine.y;

  return select(gloss, (gloss + rain * 0.25) * (1.0 - hemisphere) * (rain * 30.0), state.engine.x > 0.5);
}

// The environment a surface reflects along a world direction, as `hmodel` looks it up.
fn hmodel_reflected_environment(state: Lighting, cube_0: texture_cube<f32>, cube_1: texture_cube<f32>,
  cube_sampler: sampler, reflected: vec3<f32>) -> vec3<f32> {
  return hemisphere_environment(state, cube_0, cube_1, cube_sampler, hmodel_reflection_lookup(state, reflected));
}

// The hemisphere and ambient, times the screen's occlusion as `combine_1` multiplies `hdiffuse` and `hspecular` by
// `occ`, added to what the lights accumulated; the environment's reflection apart. Vanilla adds every reflection white;
// The extended engine's tints the lights' by their colour and multiplies the lit albedo by the hemisphere's. Directions
// are in world space; `albedo` carries the gloss in alpha.
fn hmodel_terms(state: Lighting, table: texture_3d<f32>, table_sampler: sampler, cube_0: texture_cube<f32>,
  cube_1: texture_cube<f32>, cube_sampler: sampler, albedo: vec4<f32>, light: vec4<f32>, normal_world: vec3<f32>,
  to_point_world: vec3<f32>, slice: f32, occlusion: f32, visible: vec3<f32>) -> HmodelTerms {
  let reflected: vec3<f32> = reflect(to_point_world, normal_world);
  let gloss: f32 = albedo.a;
  // The hemisphere looked up by occlusion and by how far the reflection turns from the view.
  let hemisphere: vec4<f32> = material_lookup(table, table_sampler, occlusion, 0.5 + 0.5 * dot(reflected, to_point_world),
    slice);
  // The hemisphere's light: the weather's cubes, or under linear lighting the sky's own irradiance, the baked
  // hemisphere its visibility; then the flat ambient, which the physical light levels leave out (`LightingUniform`).
  var sky: vec3<f32>;

  if (is_sky_irradiance(state)) {
    sky = sky_irradiance_at(state, normal_world);
  } else {
    sky = hemisphere_environment(state, cube_0, cube_1, cube_sampler, normal_world);
  }
  let hemisphere_diffuse: vec3<f32> = (sky * hemisphere.x + state.ambient.rgb) * visible;
  let is_extended: bool = state.engine.x > 0.5;
  let weight: vec3<f32> = hemisphere.y * hmodel_gloss_weight(state, gloss, hemisphere.x) * visible;
  let environment: vec3<f32> = hmodel_reflected_environment(state, cube_0, cube_1, cube_sampler, reflected);
  // `C = D * light`: the lit albedo, and the gloss times what the lights reflect.
  let lit: vec3<f32> = albedo.rgb * authored_diffuse(state, light.rgb + hemisphere_diffuse);
  let glossed: f32 = gloss * light.a;

  // At the authored levels the lights' specular joins the diffuse in display values as the engine's does, its weight
  // the engine's (`to_light_specular`) and the extended engine's tint the lights' colour as the engine bound it, back
  // in the engine's units, then decoded once with it: added as light, a dim moon's broad lobe stood hundreds of times
  // the engine's, laying a grey sheet over wet ground and lighting metal from within.
  if (is_light_summed(state)) {
    let scale: f32 = light_scale(state);
    let base: vec3<f32> = summed_specular(lit, light.rgb, glossed, scale, state.summed_light.x, is_extended);

    return HmodelTerms(base, environment, select(weight, weight * lit / scale, is_extended), lit);
  }

  // The extended engine's tint multiplies light by light, the lights' colour by their specular and the environment by
  // the lit albedo: the engine's values multiplied, so the lit albedo has the light's scale taken off. Under linear
  // lighting the lights' colour gives their reflection its hue alone and the specular its strength, so the reflection
  // follows the light as the diffuse does, a dim moon's no brighter.
  if (is_extended) {
    let unscaled: vec3<f32> = lit / light_scale(state);
    let tint: vec3<f32> = select(light.rgb, light.rgb / max(dot(light.rgb, vec3<f32>(1.0 / 3.0)), 1e-12),
      is_lighting_physical(state));

    return HmodelTerms(lit + tint * glossed, environment, weight * unscaled, lit);
  }

  return HmodelTerms(lit + glossed, environment, weight, lit);
}

// `hmodel` and `combine_1` whole.
fn hmodel(state: Lighting, table: texture_3d<f32>, table_sampler: sampler, cube_0: texture_cube<f32>,
  cube_1: texture_cube<f32>, cube_sampler: sampler, albedo: vec4<f32>, light: vec4<f32>, normal_world: vec3<f32>,
  to_point_world: vec3<f32>, slice: f32, occlusion: f32, visible: vec3<f32>) -> vec3<f32> {
  let terms: HmodelTerms = hmodel_terms(state, table, table_sampler, cube_0, cube_1, cube_sampler, albedo, light,
    normal_world, to_point_world, slice, occlusion, visible);

  return terms.base + terms.environment * terms.weight;
}
