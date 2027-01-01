// Lighting of the frame, as `feature/view/frame_lighting/lighting_uniform.rs` writes it, and the engine's own lighting
// functions.

#import "generated/structs"
#import "common/luminance"
#import "common/srgb"

// Returns the scale per cd/m² the frame's light is written at, which keeps any scene within a half float
// (`PreExposure`); one under the engine's light.
fn pre_exposure(state: Lighting) -> f32 {
  return state.pre_exposure.x;
}

// Returns the cd/m² of one engine unit of the weather's light under linear lighting (`LightUnits::weather`); one under
// the engine's light, which has no units.
fn light_unit(state: Lighting) -> f32 {
  return state.pre_exposure.z;
}

// Returns the scale a light in the engine's units is written at: its luminance at the pre-exposure. The sun, the
// ambient and the lamps arrive at this scale, and light made from the engine's values must be given it.
fn light_scale(state: Lighting) -> f32 {
  return light_unit(state) * pre_exposure(state);
}

// Returns the scale a local light in the engine's units, a lamp or a self-lit surface, is written at: the local lights'
// own unit (`LightUnits::local`) at the pre-exposure.
fn local_light_scale(state: Lighting) -> f32 {
  return state.pre_exposure.w * pre_exposure(state);
}

// Brightest light through a leaf in any direction, as a share of the light it can pass, and the highest strength
// (`RenderFoliageSettings::sss_intensity`). What passes goes mostly on ahead, so its peak is above one while all it
// gives over every direction stays within a fifth of the sun's light that reaches it.
const THROUGH_PEAK: f32 = 1.5;

// Returns the sun's light that foliage passes through from behind (`SSS`, from the extended engine's light model).
//
// It grows as the eye looks past the leaf into the sun, times the flora's strength and the sun's own light, up to
// `THROUGH_PEAK` of what the leaf's lit side leaves of that light. The flora's colour share mixes the sun's colour with
// its luminance. Directions share a space; `to_eye` and `to_light` start at the leaf.
fn flora_through(state: Lighting, to_eye: vec3<f32>, to_light: vec3<f32>, normal: vec3<f32>) -> vec3<f32> {
  let left: f32 = 1.0 - saturate(dot(normal, to_light));
  let amount: f32 = min(saturate(dot(to_eye, -(to_light + normal))) * state.flora.y, THROUGH_PEAK * left);
  let sun: vec3<f32> = state.sun.rgb;

  return amount * mix(vec3<f32>(luminance(sun)), sun, state.flora.z);
}

// Returns the exposure the frame is shown at: the adapted scale, or one where the view does not adapt.
fn frame_exposure(state: Lighting, exposure: Exposure) -> f32 {
  return select(1.0, exposure.adapted, state.params.z > 0.5);
}

// Returns the share of the frame's exposure at which the game's pictures (the sky, the clouds, the fog's colour) are
// shown (`Lighting::pictures`). It is one at the authored levels, where they show as under the engine's curve, and at
// the anchored levels unless they take less of the adaptation (`adapted_picture_share` in `common/sky_level`).
fn picture_share(state: Lighting) -> f32 {
  return state.pictures.x;
}

// Returns the exposure of a picture in the engine's units, such as the sky: the pictures' share of the frame's
// exposure.
//
// Where the share is of the pre-exposure (`are_pictures_pre_exposed`) it uses that instead, since the CPU set the share
// against it and the adapted exposure may be ahead of its read-back copy.
fn picture_exposure(state: Lighting, exposure: Exposure) -> f32 {
  if (are_pictures_pre_exposed(state)) {
    return light_scale(state) * picture_share(state);
  }

  return light_unit(state) * frame_exposure(state, exposure) * picture_share(state);
}

// Returns whether the pictures' share is of the pre-exposure instead of the frame's exposure (`Lighting::pictures`). It
// is at the physical levels, whose sky has its own exposure.
fn are_pictures_pre_exposed(state: Lighting) -> bool {
  return state.pictures.y > 0.5;
}

// Returns the scale from the frame's light, written at the pre-exposure, to the frame's exposure.
fn frame_scale(state: Lighting, exposure: Exposure) -> f32 {
  return frame_exposure(state, exposure) / pre_exposure(state);
}

// Returns the scale from the last frame's scene, held at the exposure it was shown at, to light at this frame's
// pre-exposure (`scene_light`).
fn previous_scale(state: Lighting, exposure: Exposure) -> f32 {
  return select(1.0, exposure.used, state.params.z > 0.5) / pre_exposure(state);
}

// Returns the scale from a history of the last frame's light to this frame's pre-exposure.
fn history_scale(state: Lighting) -> f32 {
  return state.pre_exposure.x / state.pre_exposure.y;
}

// `fWhiteIntensity` of `tonemap`, squared.
const WHITE_INTENSITY_SQUARED: f32 = 1.7 * 1.7;

// Applies `tonemap` of `common_functions.h`, the engine's curve: `x (1 + x / W²) / (1 + x)` over the scaled colour.
fn tonemap(color: vec3<f32>, scale: f32) -> vec3<f32> {
  let x: vec3<f32> = color * scale;

  return x * (1.0 + x / WHITE_INTENSITY_SQUARED) / (1.0 + x);
}

// Range the high target holds past the tonemap, `def_hdr`. The bloom is built from it.
const DEF_HDR: f32 = 9.0;

// Returns the high part of `tonemap`: the scaled colour divided by `def_hdr`, which an eight-bit target clamps to one.
fn tonemap_high(color: vec3<f32>, scale: f32) -> vec3<f32> {
  return color * scale / DEF_HDR;
}

// Luminance weights of the engine's exposure, `LUMINANCE_VECTOR` (`common_defines.h`).
const ENGINE_LUMINANCE: vec3<f32> = vec3<f32>(0.3, 0.38, 0.22);

// Returns the luminance `bloom_luminance_1` reads from a texel of the high part: twice `high`, clamped to one by its
// eight bits, weighted by `ENGINE_LUMINANCE` and multiplied by `def_hdr`.
fn engine_metered(high: vec3<f32>) -> f32 {
  return dot(min(high * 2.0, vec3<f32>(1.0)), ENGINE_LUMINANCE) * DEF_HDR;
}

// Levels of the engine's eight-bit high part (`ViewTargets::HIGH`), which its meter reads.
const HIGH_LEVELS: f32 = 255.0;

// Returns the luminance the engine's meter reads for a shown colour (`frame/exposure`), limited to `def_hdr` and
// rounded to eight bits.
//
// `shown` is what the high part holds: the land's exposed colour, which at the authored levels is the encoded scene, or
// the sky as the display shows it.
fn engine_metered_shown(shown: vec3<f32>) -> f32 {
  return engine_metered(round(saturate(shown / DEF_HDR) * HIGH_LEVELS) / HIGH_LEVELS);
}

// Returns the scale at which the engine's adaptation settles, when its meter reads `luminance` from a frame shown at
// the scale `current`.
//
// The meter reads what is shown, so the target moves with the scale. It is stable where
// `scale * (luminance / current * scale * weight + low) = wanted`, which this solves. The result is exact except for
// what the meter clipped or rounded at `current`.
fn engine_settled_scale(luminance: f32, current: f32, wanted: f32, weight: f32, low: f32) -> f32 {
  let slope: f32 = luminance * weight / max(current, 1e-6);

  return 2.0 * wanted / (low + sqrt(low * low + 4.0 * slope * wanted));
}

// Inverts `tonemap`: returns the light behind a shown colour at the scale it used, solving
// `y = x (1 + x / W²) / (1 + x)` for each channel.
fn untonemapped(colour: vec3<f32>, scale: f32) -> vec3<f32> {
  let white: f32 = WHITE_INTENSITY_SQUARED;
  let shown: vec3<f32> = max(colour, vec3<f32>(0.0));
  let lit: vec3<f32> = 0.5 * white * ((shown - 1.0) + sqrt((shown - 1.0) * (shown - 1.0) + 4.0 * shown / white));

  return lit / max(scale, 1e-4);
}

// Returns the sky's picture as light for the reflections: untonemapped, with its highlights scaled by `gain` at white.
//
// X-Ray's sky is a low-dynamic-range picture capped at the tonemap's white, while a real overcast sky is far brighter
// than the ground. A gain above one expands it (an inverse tone mapping operator, Banterle 2006), and one below dims
// it. A picture encoded for the display (`is_encoded`, linear lighting) is decoded first.
fn sky_as_light(shown: vec3<f32>, scale: f32, gain: f32, is_encoded: bool) -> vec3<f32> {
  let bright: f32 = smoothstep(0.5, 1.0, luminance(max(shown, vec3<f32>(0.0))));
  var picture: vec3<f32> = shown;

  if (is_encoded) {
    picture = srgb_decoded(shown);
  }

  return untonemapped(picture, scale) * mix(1.0, gain, bright);
}

// Returns the fog between the camera and a view space point, from 0 for none to 1 for total.
fn fog_amount(state: Lighting, position: vec3<f32>) -> f32 {
  return saturate(length(position) * state.fog.y + state.fog.x) * state.fog_color.w;
}

// Returns the share of the height fog at a world height: none at its height and above, rising smoothly to whole as far
// below the world's zero, and none while it is not drawn.
fn height_fog_share(state: Lighting, height: f32) -> f32 {
  let range: f32 = max(state.height_fog.x, 1e-3);
  let rise: f32 = saturate((range - height) / (2.0 * range));

  return rise * rise * (3.0 - 2.0 * rise) * state.height_fog.w;
}

// Returns an antiderivative over height of `height_fog_share` before its `w`.
//
// The smoothstep of `rise` integrates to `r³ - r⁴ / 2`, and `rise` falls by `1 / (2 range)` a metre. Below the fog's
// bottom the share is whole, so the sum grows one a metre.
fn height_fog_summed(range: f32, height: f32) -> f32 {
  let rise: f32 = saturate((range - height) / (2.0 * range));

  return -2.0 * range * rise * rise * rise * (1.0 - 0.5 * rise) + min(height + range, 0.0);
}

// Returns the height fog's mean share along the ray from the eye's height to a point's, or the point's own share when
// the heights are level.
//
// A straight ray crosses equal heights over equal lengths, so the mean over heights is exact. It is the closed form of
// exponential height fogs (Quilez 2010), applied to the share's smoothstep.
fn height_fog_share_along(state: Lighting, eye: f32, height: f32) -> f32 {
  let span: f32 = height - eye;

  if (abs(span) < 0.01) {
    return height_fog_share(state, height);
  }

  let range: f32 = max(state.height_fog.x, 1e-3);

  return saturate((height_fog_summed(range, height) - height_fog_summed(range, eye)) / span) * state.height_fog.w;
}

// Returns the fog between the camera and a view space point at a world height: the distance fog, thickened by the
// density of the height fog the ray passes through (`height_fog_share_along`).
fn fog_amount_at(state: Lighting, position: vec3<f32>, height: f32) -> f32 {
  let fog: f32 = fog_amount(state, position);

  return saturate(fog + height_fog_share_along(state, state.eye.y, height) * fog * state.height_fog.y);
}

// Returns the share of the sky a reflection sees at a surface where the hemisphere's visibility is `visible`.
//
// At the authored levels it is raised to the display's power, as `authored_diffuse` in `common/hmodel` raises the
// visibility inside its sum, so a crease darkens its reflection as much as its diffuse light. The share `puddle` that
// a puddle covers keeps it plain, since its reflection joins as light.
fn reflected_visibility(state: Lighting, visible: f32, puddle: f32) -> f32 {
  if (is_light_summed(state)) {
    return mix(pow(saturate(visible), SRGB_DISPLAY_POWER), visible, puddle);
  }

  return visible;
}

// Returns whether the light is at the authored levels (`LightingUniform::summed_light`): its diffuse is summed in the
// engine's units and decoded once, and its shafts are added in display values.
fn is_light_summed(state: Lighting) -> bool {
  return state.summed_light.x > 0.0;
}

// Returns the scale of a local light's colour at the authored levels: `local_light_scale` times the key light's gain
// (`LightUnits::light_gain`). Dividing by it gives a lamp's authored colour back.
fn authored_local_scale(state: Lighting) -> f32 {
  return local_light_scale(state) * state.summed_light.x;
}

// Returns whether surfaces are shaded by the shared BRDF (`common/brdf`) in place of the engine's material table, their
// coloured specular in a target of its own. They are wherever the lights add as linear light, at the anchored and the
// physical levels.
fn is_brdf_shared(state: Lighting) -> bool {
  return is_lighting_physical(state) && !is_light_summed(state);
}

// Returns whether the light is at the anchored levels (`LightingUniform::environment.w`): each light is decoded over
// the lights under it (`anchored_light`).
fn is_light_anchored(state: Lighting) -> bool {
  return state.environment.w > 0.5;
}

// Returns whether the lighting is linear (`RenderColorSpace::Linear`), from `shading.w`. It equals the camera's
// `output.w`, for shared functions that take the lighting and not the camera.
fn is_lighting_physical(state: Lighting) -> bool {
  return state.shading.w > 0.5;
}

// Returns the sun's colour as the engine binds it, for a pass mixing it into a shown colour.
//
// Where the light is physical, the units and the pre-exposure are taken off and the result encoded. At the anchored
// levels, whose sun is anchored over the hemisphere and the ambient, it is the weather's own (`summed_light.yzw`).
fn sun_shown(state: Lighting) -> vec3<f32> {
  if (is_light_anchored(state)) {
    return state.summed_light.yzw;
  }

  let sun: vec3<f32> = state.sun.rgb / light_scale(state);

  if (is_lighting_physical(state)) {
    return srgb_encoded(sun);
  }

  return sun;
}

// Mixes light towards the fog's light by `amount` in display values, as the engine does, since its amounts are tuned
// for that. Under linear lighting both are encoded without the light's scale for the mix, and the result is decoded
// back.
fn fog_mixed(state: Lighting, light: vec3<f32>, fog: vec3<f32>, amount: f32) -> vec3<f32> {
  if (!is_lighting_physical(state)) {
    return mix(light, fog, amount);
  }

  let scale: f32 = light_scale(state);

  return srgb_decoded(mix(srgb_encoded(light / scale), srgb_encoded(fog / scale), amount)) * scale;
}
