#import "common/display_transform"
#import "common/lighting"
#import "common/sky_harmonics"

// Fog colour along a view, shared by every pass that fogs, so land, water, glass and reflections fog alike.
//
// It is the weather's `fog_color`, or at the anchored levels the drawn sky along the view, as in HDRP's fog in Sky
// Color mode and Godot's `fog_aerial_perspective`. The view's fog settings hold the sky's share
// (`RenderFogSettings::sky_color`).

// Returns the fog's colour along a world direction as a display value, like the weather's `fog_color`.
//
// `sky_reflected.w` mixes it towards the sky along the view, blurred by its harmonics: the cosine lobe of
// `sky_irradiance_at` without the anchored level's scale, encoded. The share is zero except at the anchored levels
// while the harmonics hold the sky's shape (`LightingUniform::sky_reflected`).
fn fog_shown_toward(state: Lighting, direction: vec3<f32>) -> vec3<f32> {
  let share: f32 = state.sky_reflected.w;

  if (share <= 0.0) {
    return state.fog_color.rgb;
  }

  let sky: vec3<f32> = sky_irradiance_at(state, direction) /
    (max(light_scale(state), 1e-12) * max(state.sky_reflected.rgb, vec3<f32>(1e-6)));

  return mix(state.fog_color.rgb, srgb_encoded(sky), share);
}

// Returns the fog's colour along a world direction as light at the light's scale, decoded where the light is physical.
fn fog_colour_light(state: Lighting, direction: vec3<f32>) -> vec3<f32> {
  let shown: vec3<f32> = fog_shown_toward(state, direction);

  if (is_lighting_physical(state)) {
    return srgb_decoded(shown) * light_scale(state);
  }

  return shown * light_scale(state);
}

// Returns the fog's colour along a world direction as the frame shows it, at the pictures' share of the exposure.
// Passes that mix it into a shown colour use `fog_shown_toward` instead.
fn fog_light(state: Lighting, direction: vec3<f32>) -> vec3<f32> {
  return fog_colour_light(state, direction) * picture_share(state);
}

// Returns the fog's light converted for the frame's display, as the sky the fog stands against is. Passes that draw the
// fog into the frame, or take it out of a kept one, use it. The reflections' cube, the probe and the traced light hold
// the sky unconverted, so they take the fog's light as it is.
fn fog_for_display(state: Lighting, light: vec3<f32>) -> vec3<f32> {
  // The pre-exposure stands for the frame's exposure, which it follows a frame or two behind.
  return picture_light_for_display(light, state.display);
}

// Returns the fog's colour towards a view space point at a world height, seen along a world `direction`. It turns to
// the sun's colour where the height fog lies and the view faces the sun.
//
// The mix is in display values, as in the engine and in `fog_mixed`. Mixed as linear light, a full-strength sun would
// outweigh the fog's colour several times.
fn fog_color_at(state: Lighting, position: vec3<f32>, direction: vec3<f32>, height: f32) -> vec3<f32> {
  let facing: f32 = saturate(dot(state.to_sun.xyz, normalize(position)));
  let share: f32 = facing * height_fog_share(state, height) * state.height_fog.z;
  let fog: vec3<f32> = fog_colour_light(state, direction);

  // The sun's turn belongs to the fog's picture too, so it takes the same share of the exposure.
  return fog_mixed(state, fog, state.sun.rgb, share) * picture_share(state);
}
