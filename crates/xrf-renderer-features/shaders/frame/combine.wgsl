#import "common/camera"
#import "common/scene_light"
#import "common/octahedral"
#import "common/lighting"
#import "common/fog_colour"
#import "common/hmodel"
#import "common/sky"
#import "common/fullscreen"
#import "common/occlusion"
#import "common/reflection_trace"
#import "common/studio"
#import "common/display_transform"

// Combines the frame: `hmodel` and `combine_1` over the accumulated light, then the fog and tonemap of `combine_2`,
// faded into the weather's sky. A second target takes the high part of `combine_1` and of the sky, the bloom's source.
// An unlit view shows the raw albedo.

// Inputs whose layout is not obvious:
// - ambient occlusion: visibility, then distance along the view, at half the frame's size;
// - the sky behind the fog, at half the frame's size;
// - indirect light: colour, then distance along the view, gathered at half the frame's size or traced at its size;
// - reflections: reflected colour, then 1, at the size they are traced at.
#import "generated/frame/combine"

// Sky share below which the sky behind changes no pixel by half an 8-bit step: 1 / 512.
const UNSEEN_SKY: f32 = 0.001953125;

// Default backdrop where nothing is drawn, not even sky or fog: the level viewer's #202428.
const BACKDROP: vec3<f32> = vec3<f32>(32.0, 36.0, 40.0) / 255.0;

// Returns the view space direction through a pixel of the viewport.
fn pixel_toward(pixel: vec2<f32>) -> vec3<f32> {
  return camera_view_ray(camera_view_position(pixel, 0.5));
}

// Converts a view space direction to world space.
fn world_direction(toward: vec3<f32>) -> vec3<f32> {
  return normalize((transpose(camera.view) * vec4<f32>(toward, 0.0)).xyz);
}

// Returns the offset in metres from the camera to a view space point, along the world's axes.
fn world_offset(position: vec3<f32>) -> vec3<f32> {
  return (transpose(camera.view) * vec4<f32>(position, 0.0)).xyz;
}

// Evaluates `hmodel` at the G-buffer's view space normal and point, with the environment reflection kept separate.
fn shaded_terms(albedo: vec4<f32>, light: vec4<f32>, normal: vec3<f32>, position: vec3<f32>, slice: f32,
  occlusion: f32, visible: vec3<f32>) -> HmodelTerms {
  return hmodel_terms(lighting, material_lut, lut_sampler, sky_environment_0, sky_environment_1, sky_clamp, albedo,
    light, world_direction(normal), world_direction(camera_view_ray(position)), slice, occlusion, visible);
}

// Returns the backdrop at an empty pixel, plain or as a checkerboard.
fn backdrop_at(pixel: vec2<f32>) -> vec3<f32> {
  let backdrop: vec3<f32> = select(BACKDROP, camera.backdrop.rgb, camera.backdrop.w > 0.5);
  let checkerboard: vec4<f32> = camera.backdrop_checkerboard;

  if (checkerboard.w <= 0.0) {
    return backdrop;
  }

  let cell: vec2<i32> = vec2<i32>(floor(pixel / checkerboard.w));

  return select(backdrop, checkerboard.rgb, ((cell.x + cell.y) & 1) == 1);
}

// Converts a backdrop colour to the scene value the display shows as exactly that colour, whatever the tonemap or
// grading.
fn scene_from_backdrop(shown: vec3<f32>) -> vec3<f32> {
  if (is_light_linear()) {
    return scene_for_display(shown, lighting.display);
  }

  return scene_from_shown(shown);
}

// Tonemapped scene and its high part (`low` and `high` of `tonemap`).
struct CombineOutput {
  @location(0) low: vec4<f32>,
  @location(1) high: vec4<f32>,
};

// Packs a pixel's tonemapped colour and high part.
fn combined(low: vec3<f32>, high: vec3<f32>) -> CombineOutput {
  return CombineOutput(vec4<f32>(low, 1.0), vec4<f32>(high, 1.0));
}

// Shift of the ground seen through a puddle, in metres per unit of ripple tilt, and the puddle values over which it
// fades in.
const REFRACTION_SHIFT: f32 = 0.25;
const REFRACTION_FROM: vec2<f32> = vec2<f32>(0.6, 0.8);

// Returns the albedo of the ground seen through a puddle, read where the ripples refract the view. The shift follows
// the ripples' tilt from the level up and fades in as the puddle deepens, as in Screen Space Shaders. The pixel keeps
// its own albedo where the shifted texel is not water.
fn refracted_albedo(texel: vec2<i32>, albedo: vec4<f32>, normal: vec3<f32>, distance: f32) -> vec3<f32> {
  let puddle: f32 = load_frame_target(wet_surface, texel).g;
  let strength: f32 = smoothstep(REFRACTION_FROM.x, REFRACTION_FROM.y, puddle);

  if (strength <= 0.0) {
    return albedo.rgb;
  }

  let tilt: vec3<f32> = normal - (camera.view * vec4<f32>(0.0, 1.0, 0.0, 0.0)).xyz;
  let pixels: f32 = REFRACTION_SHIFT / camera_pixel_footprint(max(distance, 0.1));
  let size: vec2<i32> = vec2<i32>(textureDimensions(albedo_target));
  let at: vec2<i32> = clamp(texel + vec2<i32>(round(vec2<f32>(tilt.x, -tilt.y) * pixels * strength)), vec2<i32>(0),
    size - 1);

  if (load_frame_target(wet_surface, at).g < REFRACTION_FROM.x) {
    return albedo.rgb;
  }

  return authored_colour(textureLoad(albedo_target, at, 0).rgb);
}

// Returns the light `shaded` with a reflection of `radiance` joined to it by its share `brdf`. The diffuse light gives
// up that share, so the two never exceed the light that reaches the surface.
//
// At the authored levels a dry surface sums both as display values in the engine's units, as the engine adds its
// reflections to `hmodel`'s before its display decodes them. So does a wet one, whose own colour the light of a bright
// sky would veil in grey. A puddle joins as light at every level, by the share of the surface it covers: summed as a
// display value, a small share of a bright sky decodes to almost none over its dark floor, and it turns black.
fn reflection_joined(state: Lighting, shaded: vec3<f32>, diffuse: vec3<f32>, radiance: vec3<f32>, brdf: vec3<f32>,
  water: WaterFilm) -> vec3<f32> {
  let joined: vec3<f32> = max(shaded + (radiance - diffuse) * brdf, vec3<f32>(0.0));

  if (!is_light_summed(state) || water.puddle >= 1.0) {
    return joined;
  }

  let unit: f32 = light_scale(state);
  let shown: vec3<f32> = srgb_encoded(max(shaded, vec3<f32>(0.0)) / unit) +
    (srgb_encoded(radiance / unit) - srgb_encoded(max(diffuse, vec3<f32>(0.0)) / unit)) * brdf;
  let summed: vec3<f32> = srgb_decoded(shown) * unit;

  // A surface without a puddle returns the sum itself, so no backend's `mix` can touch its bits.
  return select(summed, mix(summed, joined, water.puddle), water.puddle > 0.0);
}

@fragment
fn fs_combine(in: FullscreenVarying) -> CombineOutput {
  let texel: vec2<i32> = vec2<i32>(in.clip.xy);
  let depth: f32 = textureLoad(depth_target, texel, 0);
  let is_lit: bool = lighting.params.y > 0.5;
  let scale: f32 = frame_scale(lighting, exposure);
  let exposed: f32 = picture_exposure(lighting, exposure);
  let is_fogged: bool = is_lit && lighting.fog_color.w > 0.5;
  // Empty pixels show the sky when the frame draws one.
  let is_sky_drawn: bool = is_lit && lighting.fog.w > 0.5;
  let toward: vec3<f32> = pixel_toward(in.clip.xy);
  let direction: vec3<f32> = world_direction(toward);
  let position: vec3<f32> = camera_view_position(in.clip.xy, max(depth, 1e-7));
  let fog: f32 = select(0.0, fog_amount(lighting, position), is_fogged);
  // Anything in total fog shows only the sky or the fog, so it counts as empty.
  let is_empty: bool = depth <= 0.0 || fog >= 1.0;

  if (is_empty) {
    // `sky2.ps`. When the height fog fades surfaces only past a share, use the sky the far ground fades into, so the
    // two meet where the fog ends.
    if (is_sky_drawn) {
      var sky: vec3<f32> = sky_drawn(lighting, direction, toward, exposed);

      if (lighting.sky_fade.w > 0.5) {
        sky = sky_over_ground(lighting, haze_map, direction, toward, exposed, lighting.fog.z > 0.5);
      }

      // Convert the picture so the frame's display shows it as the engine's curve would.
      let scene_sky: vec3<f32> = scene_from_shown(picture_for_display(sky, lighting.display));

      return combined(scene_sky, sky_high(sky, scene_sky));
    }

    if (is_fogged) {
      let fog_seen: vec3<f32> = fog_for_display(lighting, fog_light(lighting, direction));

      return combined(scene_from_light(fog_seen, scale), tonemap_high(fog_seen, scale));
    }

    return combined(scene_from_backdrop(backdrop_at(in.clip.xy)), vec3<f32>(0.0));
  }

  var albedo: vec4<f32> = textureLoad(albedo_target, texel, 0);

  albedo = vec4<f32>(authored_colour(albedo.rgb), albedo.a);

  if (!is_lit) {
    return combined(scene_from_shown(albedo.rgb), vec3<f32>(0.0));
  }

  let material: vec4<f32> = textureLoad(material_target, texel, 0);
  let light: vec4<f32> = textureLoad(light_target, texel, 0);
  let normal: vec3<f32> = octahedral_decode(textureLoad(normal_target, texel, 0).xy);

  albedo = vec4<f32>(refracted_albedo(texel, albedo, normal, -position.z), albedo.a);

  // Share of the hemisphere and ambient light that reaches the point, `occ` in `combine_1`.
  let searched: f32 = select(1.0, upsampled_occlusion(occlusion_target, floor(in.clip.xy), -position.z),
    lighting.params.w > 0.5);
  let visible: f32 = received_occlusion(searched, material.a, lighting.flora.w);
  let bounced: vec3<f32> = bounced_occlusion(visible, albedo.rgb, lighting.params.x);
  let occlusion: f32 = mix(1.0, material.x, camera.switches.z);
  // The lights' specular uses the gloss of the engine's own wetting, without the reach added for traced reflections. Of
  // a puddle's water gloss it takes only the share the water reflects at this angle (its Fresnel times the coat's
  // share). All of that gloss would spread the engine's lobe over the puddle, brighter than the sky it reflects; none
  // of it would lose a lamp's glint at grazing angles.
  let reach: vec4<f32> = load_frame_target(wet_reach, texel);
  let wet: vec4<f32> = load_frame_target(wet_surface, texel);
  let water: WaterFilm = water_film(wet, reach, lighting.reflection_cut.w);
  let facing: f32 = saturate(dot(normal, -camera_view_ray(position)));
  let water_seen: f32 = environment_brdf(vec3<f32>(COAT_F0), 0.0, facing).x * lighting.reflection_cut.w *
    saturate(wet.r / max(wet.g, 1e-3));
  let lit_gloss: f32 = max(albedo.a - reach.x - reach.y * (1.0 - saturate(water_seen)), 0.0);
  var lit_light: vec4<f32> = light;

  // Remove the water's gloss from the sun's or moon's share of that specular, taken from the sun pass's own term
  // (`light_sun`) and its shadow. The broad lobe of a distant light would lay a grey sheet over a moonlit puddle; the
  // water shows it as the glint below instead.
  if (reach.y > 0.0 && lit_gloss > 0.0) {
    let sun_lit: f32 = lighting.sun.w * light_terms(material_lut, lut_sampler, lighting.to_sun.xyz, normal,
      camera_view_ray(position), material.z).y * textureLoad(sun_seen, texel, 0).x;
    let water_kept: f32 = min(reach.y * saturate(water_seen), lit_gloss);

    lit_light.a = max(light.a - sun_lit * water_kept / lit_gloss, 0.0);
  }

  let terms: HmodelTerms = shaded_terms(vec4<f32>(albedo.rgb, lit_gloss), lit_light, normal, position, material.z,
    occlusion, bounced);
  var shaded: vec3<f32> = terms.base;
  // Diffuse light alone, which gives up the share the screen-space specular takes.
  var diffuse: vec3<f32> = terms.lit;

  // Light bounced by the frame's surfaces, applied to the albedo like the hemisphere's.
  if (lighting.indirect.x > 0.5) {
    let indirect: vec3<f32> = albedo.rgb * upsampled_light(indirect_light, floor(in.clip.xy), -position.z);

    shaded += indirect;
    diffuse += indirect;
  }

  // Reflections come before the fog, which lies in front of them too. Cube map mode adds the environment of `hmodel` at
  // the engine's own weight. Screen space mode replaces it with the split-sum environment BRDF, from the surface's
  // head-on reflectance (dielectric, metal by gloss, or water under a puddle's coat) and its roughness (from the gloss,
  // widened by the ripples the wet patch filtered away). It weights the traced reflection, or the prefiltered sky as
  // far as the hemisphere sees it where nothing was traced.
  if (lighting.reflections.x > 0.5) {
    let surface: SurfaceMaterial = reflecting_surface(texel, albedo, material, wet, reach);
    let roughness: f32 = surface.roughness;
    let head_on: vec3<f32> = surface.head_on;
    let brdf: vec3<f32> = reflected_share(surface, facing) * lighting.reflections.z;
    // Full-size history the reflections were resolved into, or an empty texel where none are traced.
    let traced: vec4<f32> = load_frame_target(reflections, texel);
    // The traced reflection fades into the prefiltered sky towards the trace's roughness limit.
    let kept: f32 = select(0.0, smoothstep(lighting.reflection_cut.y, lighting.reflection_cut.x, roughness),
      traced.a >= 0.0);
    var radiance: vec3<f32> = max(traced.rgb, vec3<f32>(0.0));

    if (kept < 1.0) {
      let reflected: vec3<f32> = world_direction(reflect(camera_view_ray(position), normal));
      let aimed: vec3<f32> = reflection_probe_direction(sky_prefiltered, sky_clamp, world_offset(position), reflected);
      let sky: vec3<f32> = prefiltered_sky(sky_prefiltered, sky_clamp, aimed, roughness) * light_scale(lighting) *
        specular_occlusion(facing, reflected_visibility(lighting, occlusion * visible, water.puddle), roughness);

      radiance = mix(sky, radiance, kept);
    }

    shaded = reflection_joined(lighting, shaded, diffuse, radiance, brdf, water);

    // Sun glint on a surface's water film, which the engine's specular leaves out: the sun's disc in the film's lobe,
    // by the coverage of the puddle's coat or the wet reach and by the sun pass's shadow. Under the shared BRDF the
    // sun reflects off the wet gloss itself (below).
    let film: f32 = saturate(wet.r + reach.x) * surface.specular_weight;

    if (film > 0.0 && !is_brdf_shared(lighting)) {
      let seen: f32 = textureLoad(sun_seen, texel, 0).x;

      shaded += lighting.sun.rgb * sun_glint(normal, -camera_view_ray(position), lighting.to_sun.xyz, roughness, head_on) *
        film * seen * lighting.reflections.z;
    }
  } else {
    shaded += terms.environment * terms.weight;
  }

  // Studio panels an object is shown in, added over its other reflections.
  if (lighting.reflection_cut.z > 0.0) {
    let surface: SurfaceMaterial = reflecting_surface(texel, albedo, material, wet, reach);
    let seen: f32 = specular_occlusion(facing, reflected_visibility(lighting, occlusion * visible, 0.0),
      surface.roughness);

    shaded += reflected_share(surface, facing) * seen *
      studio_light(reflect(camera_view_ray(position), normal), surface.roughness) * lighting.reflection_cut.z *
      light_scale(lighting);
  }

  // The sun and the lamps shade by the shared BRDF, wet gloss included, their coloured specular in its own target.
  if (is_brdf_shared(lighting)) {
    shaded += textureLoad(specular_target, texel, 0).rgb * water.strength;
  }

  // The engine fogs towards `fog_color` before the tonemap, then fades both parts into the sky by the fog squared
  // (`skyblend` in either's alpha). The height fog thickens and tints only the first. The fade into the sky follows the
  // distance fog, by its square or only past a share of it, so the middle distance is veiled rather than transparent to
  // the sky.
  let height: f32 = camera.position.y + (transpose(camera.view) * vec4<f32>(position, 0.0)).y;
  let thickened: f32 = select(0.0, fog_amount_at(lighting, position, height), is_fogged);
  let fog_seen: vec3<f32> = fog_for_display(lighting, fog_color_at(lighting, position, direction, height));
  let fogged: vec3<f32> = fog_mixed(lighting, shaded, fog_seen, thickened);

  let finished: vec3<f32> = scene_from_light(fogged, scale);
  let high: vec3<f32> = tonemap_high(fogged, scale);

  let behind_share: f32 = select(fog * fog, smoothstep(lighting.sky_fade.x, 1.0, fog), lighting.sky_fade.w > 0.5);

  // Skip the sky where its share cannot change a pixel by half an 8-bit step.
  if (!is_sky_drawn || behind_share < UNSEEN_SKY) {
    return combined(finished, high);
  }

  // The sky behind is soft, so it is drawn at half size and filtered, with each texel weighted by whether it was drawn.
  let behind: vec4<f32> = textureSampleLevel(sky_behind_map, sky_clamp, in.clip.xy / camera.viewport.xy, 0.0);
  let sky: vec3<f32> = behind.rgb / max(behind.a, 1e-4);

  let behind_scene: vec3<f32> = scene_from_shown(picture_for_display(sky, lighting.display));

  return combined(mix(finished, behind_scene, behind_share), mix(high, sky_high(sky, behind_scene), behind_share));
}

// Returns the reflective properties of the pixel's surface, under the water on it.
fn reflecting_surface(texel: vec2<i32>, albedo: vec4<f32>, material: vec4<f32>, wet: vec4<f32>, reach: vec4<f32>)
  -> SurfaceMaterial {
  return gbuffer_surface_material(normal_target, depth_target, texel, albedo, material, wet, reach,
    lighting.reflection_cut.w, is_brdf_shared(lighting));
}

// Returns the sky's high part, the bloom's source: the picture as drawn over `def_hdr`, as in the engine. Under linear
// lighting it takes the light the scene holds (`held`) instead, so the bloom weighs the sky as it weighs the land.
fn sky_high(sky: vec3<f32>, held: vec3<f32>) -> vec3<f32> {
  if (is_light_linear()) {
    return held / DEF_HDR;
  }

  return sky / DEF_HDR;
}
