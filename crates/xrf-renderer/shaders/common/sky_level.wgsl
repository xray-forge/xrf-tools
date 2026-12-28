#import "common/lighting"
#import "common/math"

// The parts of the frame's `Lighting` that depend on the sky projected this frame (`frame/sky_irradiance`), which the
// CPU leaves open.

// The drawn sky, projected, and the hemisphere the game authors with it, in the engine's units.
struct ProjectedSky {
  // Irradiance over π as order-2 spherical harmonics, already convolved with the cosine.
  harmonics: array<vec3<f32>, 9>,
  // First coefficient of the authored hemisphere, and its light on a level surface facing up (`authored_hemisphere`:
  // the engine's square of the hemisphere's colour and the cubes, with the look's hemisphere scale).
  authored: vec3<f32>,
  authored_zenith: vec3<f32>,
};

// Share of the authored hemisphere's level below which the sky's picture counts as black and has no shape to light by.
const DARK_SKY_SHARE: f32 = 1e-4;
// Least share of the sky's luminance counted for a channel when it is scaled to the authored hemisphere's colour, so a
// channel the picture all but lacks is not blown up.
const LEAST_CHANNEL_SHARE: f32 = 0.05;
// Least divisor.
const LEAST_DIVISOR: f32 = 1e-30;

// Returns the irradiance over π that harmonics give a level surface facing up: `sky_harmonics_basis` at the zenith,
// without the terms that vanish there.
fn sky_zenith(harmonics: array<vec3<f32>, 9>) -> vec3<f32> {
  return harmonics[0] * 0.282095 + harmonics[1] * 0.488603 - harmonics[6] * 0.315392 - harmonics[8] * 0.546274;
}

// Returns the lighting `state` with the parts the projected sky sets: the hemisphere's harmonics, the scale of the
// sky's reflections, the fog's share of the sky's colour and, at the anchored levels, the sun and the pictures' share of
// the frame's exposure, which has adapted to `adapted`.
//
// - Authored levels: the harmonics keep the sky's shape and each channel is scaled so a level surface facing up takes
//   what the authored hemisphere gives it. The match is at the zenith and not on the sphere's mean, at which a cloudy,
//   top-heavy sky lights level ground a quarter too brightly. A sky too dark to have a shape lights evenly at the
//   authored level.
// - Anchored levels: the same, with the hemisphere anchored over the weather's ambient (`anchored_light`).
// - Physical levels: the sky's own light, in the unit it gives the weather's (`physical_sky`).
fn levelled_lighting(state: Lighting, level: SkyLevel, sky: ProjectedSky, adapted: f32) -> Lighting {
  if (are_pictures_pre_exposed(state)) {
    return physical_sky(state, level, sky.harmonics);
  }

  let is_anchored: bool = is_light_anchored(state);
  let ambient: vec3<f32> = level.ambient.rgb;
  // Ratio of each channel's anchored light to its authored light at the zenith.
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

  // The sun stands over the ambient and the hemisphere of a level surface facing up, and its specular follows it.
  let sun: vec3<f32> = anchored_light(state.summed_light.yzw, sky.authored_zenith + ambient);

  lit.sun = vec4<f32>(sun, light_specular(sun)) * light_scale(state);
  lit.sky_reflected = select(vec4<f32>(1.0, 1.0, 1.0, 0.0), vec4<f32>(scale, level.fog_share), is_shaped);
  lit.pictures.x = adapted_picture_share(level, adapted);

  return lit;
}

// Returns the share of the frame's exposure the pictures take at the anchored levels: of the stops the adaptation
// brightens the frame by, only `SkyLevel::sky_adaptation`, and all of those it darkens it by. A night's sky is an
// eight-bit picture, whose steps and coarse texels show once it is brightened with the land.
fn adapted_picture_share(level: SkyLevel, adapted: f32) -> f32 {
  let brightened: f32 = max(adapted / level.held_exposure, 1.0);

  return pow(brightened, level.sky_adaptation - 1.0);
}

// Returns the lighting at the physical levels: the sky's own harmonics times the look's hemisphere scale, in the unit
// that lights a level surface as the world's sky does (`SkyLevel::sky_illuminance`). A black sky keeps the CPU's unit.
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

// Returns the physical lighting with the weather's light at `unit` cd/m², and the share of the pre-exposure its
// pictures are shown at (`PictureLaw`).
fn lighting_in_unit(state: Lighting, level: SkyLevel, unit: f32) -> Lighting {
  let law: vec4<f32> = level.picture_law;
  let exposure: f32 = exp2(clamp(law.x + law.y * log2(unit), law.z, law.w));
  var lit: Lighting = state;

  lit.pre_exposure.z = unit;
  lit.pictures.x = exposure / max(light_scale(lit), LEAST_DIVISOR);

  return lit;
}

// Returns a linear light's specular strength: the engine's `u_diffuse2s` without its softening below one, so it is
// proportional to the light (`get_light_specular`).
fn light_specular(light: vec3<f32>) -> f32 {
  return 4.0 * dot(light, vec3<f32>(1.0 / 3.0));
}
