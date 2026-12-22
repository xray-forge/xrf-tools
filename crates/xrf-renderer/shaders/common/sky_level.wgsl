#import "common/lighting"
#import "common/math"

// The frame's lighting brought to the light's level by the sky projected this frame (`frame/sky_irradiance`): what the
// CPU leaves open of `Lighting`, since the sky's own light alone settles it.

// The sky as the frame draws it, projected, and the hemisphere the game authors beside it, in the engine's units.
struct ProjectedSky {
  // The irradiance over π as order-2 spherical harmonics, already convolved by the cosine.
  harmonics: array<vec3<f32>, 9>,
  // The authored hemisphere's first coefficient, and what it gives a level surface facing up (`authored_hemisphere`:
  // the engine's own square of the hemisphere colour and the cubes, the look's hemisphere scale in it).
  authored: vec3<f32>,
  authored_zenith: vec3<f32>,
};

// The share of the authored hemisphere's level under which the sky's own picture is taken for dark: a night sky drawn
// black, whose shape says nothing.
const DARK_SKY_SHARE: f32 = 1e-4;
// The share of the sky's luminance a channel of its picture is held to when the levels take the authored hemisphere's
// colour, so a channel the picture all but lacks is not lifted from nothing.
const LEAST_CHANNEL_SHARE: f32 = 0.05;
// The least a value is divided by.
const LEAST_DIVISOR: f32 = 1e-30;

// The irradiance over π harmonics give a level surface facing up: the nine of `sky_harmonics_basis` at the zenith,
// where the first, the second by y and the third band's two that do not vanish are left.
fn sky_zenith(harmonics: array<vec3<f32>, 9>) -> vec3<f32> {
  return harmonics[0] * 0.282095 + harmonics[1] * 0.488603 - harmonics[6] * 0.315392 - harmonics[8] * 0.546274;
}

// The lighting `state` as the sky projected lights it at the light's level: the harmonics the hemisphere is lit by, what
// the sky's reflections are multiplied by, the fog's share of the sky's colour, and at the anchored levels the sun,
// which stands over the hemisphere.
//
// At the authored levels the harmonics keep the sky's shape, each channel's own, scaled so a level surface facing up
// takes what the authored hemisphere gives it, as the game lights its hemisphere: a night sky's picture lights a
// fraction of the hemisphere the game authors and leaves the side away from the moon black, and a sky's picture tints
// the shade it lights its own colour, a day's blue grey where the game's hemisphere is warmer. Matched at the zenith,
// as HDRP levels a sky by its upper hemisphere's illuminance, not on the sphere's mean, at which a top-heavy cloudy sky
// lights level ground a quarter over the game's. A sky too dark to have a shape lights evenly at the authored
// hemisphere's level. At the anchored levels as at the authored, the hemisphere anchored over the weather's ambient
// (`anchored_light`). At the physical levels the sky's own light, in the unit it gives the weather's (`physical_sky`).
fn levelled_lighting(state: Lighting, level: SkyLevel, sky: ProjectedSky) -> Lighting {
  if (are_pictures_pre_exposed(state)) {
    return physical_sky(state, level, sky.harmonics);
  }

  let is_anchored: bool = is_light_anchored(state);
  let ambient: vec3<f32> = level.ambient.rgb;
  // Each channel keeps its zenith's share of its anchored light.
  let kept: vec3<f32> = select(
    vec3<f32>(1.0),
    anchored_light(sky.authored_zenith, ambient) / max(sky.authored_zenith, vec3<f32>(LEAST_DIVISOR)),
    is_anchored,
  );
  let even: vec3<f32> = sky.authored * kept;
  let zenith: vec3<f32> = sky.authored_zenith * kept;
  let own_zenith: vec3<f32> = sky_zenith(sky.harmonics);
  let is_shaped: bool = luminance(sky.harmonics[0]) * level.ambient.w > luminance(even) * DARK_SKY_SHARE &&
    luminance(own_zenith) * level.ambient.w > luminance(zenith) * DARK_SKY_SHARE;
  let scale: vec3<f32> = zenith / max(own_zenith, vec3<f32>(luminance(own_zenith) * LEAST_CHANNEL_SHARE));
  var lit: Lighting = state;

  for (var term: u32 = 0u; term < 9u; term++) {
    let unshaped: vec3<f32> = select(vec3<f32>(0.0), even, term == 0u);

    lit.sky_harmonics[term] = vec4<f32>(select(unshaped, sky.harmonics[term] * scale, is_shaped), 0.0);
  }

  if (!is_anchored) {
    return lit;
  }

  // The sun over the hemisphere a level surface facing up takes and the ambient, its specular following it.
  let sun: vec3<f32> = anchored_light(state.summed_light.yzw, sky.authored_zenith + ambient);

  lit.sun = vec4<f32>(sun, light_specular(sun)) * light_scale(state);
  lit.sky_reflected = select(vec4<f32>(1.0, 1.0, 1.0, 0.0), vec4<f32>(scale, level.fog_share), is_shaped);

  return lit;
}

// The lighting at the physical levels: the sky's own harmonics by the look's hemisphere scale, in the unit that has them
// light a level surface as the world's sky does (`SkyLevel::sky_illuminance`), in place of the CPU's while they give
// none.
fn physical_sky(state: Lighting, level: SkyLevel, harmonics: array<vec3<f32>, 9>) -> Lighting {
  let zenith: f32 = luminance(sky_zenith(harmonics)) * level.ambient.w;
  var lit: Lighting = state;

  if (zenith > 0.0) {
    lit = lighting_in_unit(state, level, level.sky_illuminance / (PI * zenith));
  }

  for (var term: u32 = 0u; term < 9u; term++) {
    lit.sky_harmonics[term] = vec4<f32>(harmonics[term] * level.ambient.w, 0.0);
  }

  return lit;
}

// The lighting at the physical levels with the weather's light at `unit` cd/m², and with it the share of the
// pre-exposure the pictures are shown at (`PictureLaw`).
fn lighting_in_unit(state: Lighting, level: SkyLevel, unit: f32) -> Lighting {
  let law: vec4<f32> = level.picture_law;
  let exposure: f32 = exp2(clamp(law.x + law.y * log2(unit), law.z, law.w));
  var lit: Lighting = state;

  lit.pre_exposure.z = unit;
  lit.pictures.x = exposure / max(light_scale(lit), LEAST_DIVISOR);

  return lit;
}

// What a linear light contributes to specular, `u_diffuse2s` of it without its softening below one, so the specular
// follows the light as the diffuse does (`get_light_specular`).
fn light_specular(light: vec3<f32>) -> f32 {
  return 4.0 * dot(light, vec3<f32>(1.0 / 3.0));
}
