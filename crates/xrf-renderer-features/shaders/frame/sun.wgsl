#import "common/camera"
#import "common/octahedral"
#import "common/lighting"
#import "common/image_based_lighting"
#import "common/fullscreen"
#import "common/sun_shadow"
#import "common/noise"
#import "common/screen_plane"
#import "common/occlusion"
#import "common/scene_light"
#import "common/brdf"
#import "common/reflection_trace"

// Lights every drawn pixel by the sun: its colour times the material's terms, times its visible share from the
// cascades' maps or the traced shadow, and from the contact shadows. Diffuse goes to colour and specular to alpha. A
// second target keeps the visible share, which shadows combine's glint on a water film.
//
// Where the lights add as linear light (`fs_sun_split`) the shared BRDF is used instead: Lambert's cosine into the
// light, and GGX's coloured specular, widened by the sun's disc (`sun_glint`), into its own target.

#import "generated/frame/sun"

// The sun's light at a pixel and its visible share.
struct SunTargets {
  @location(0) light: vec4<f32>,
  @location(1) seen: vec4<f32>,
};

// The sun's light, its visible share, and the coloured specular apart from the light.
struct SunSplitTargets {
  @location(0) light: vec4<f32>,
  @location(1) seen: vec4<f32>,
  @location(2) specular: vec4<f32>,
};

@fragment
fn fs_sun(in: FullscreenVarying) -> SunTargets {
  let lit: SunSplitTargets = light_sun(in, false, false);

  return SunTargets(lit.light, lit.seen);
}

@fragment
fn fs_sun_traced(in: FullscreenVarying) -> SunTargets {
  let lit: SunSplitTargets = light_sun(in, true, false);

  return SunTargets(lit.light, lit.seen);
}

@fragment
fn fs_sun_split(in: FullscreenVarying) -> SunSplitTargets {
  return light_sun(in, false, true);
}

@fragment
fn fs_sun_split_traced(in: FullscreenVarying) -> SunSplitTargets {
  return light_sun(in, true, true);
}

// Returns the world normal of a drawn pixel's plane from the depth around it, as the receiver for the cascades'
// compare; the G-buffer's normal would tilt it by its bumps.
fn world_plane(texel: vec2<i32>, pixel: vec2<f32>, position: vec3<f32>) -> vec3<f32> {
  let plane: vec3<f32> = screen_plane_normal(depth_target, texel, pixel, position);

  return normalize((transpose(camera.view) * vec4<f32>(plane, 0.0)).xyz);
}

// Lights a pixel by the sun, shadowed by the cascades or, when `is_traced`, by the traced shadow, with the material
// table's terms or, when `is_split`, with the shared BRDF's diffuse and coloured specular.
fn light_sun(in: FullscreenVarying, is_traced: bool, is_split: bool) -> SunSplitTargets {
  let texel: vec2<i32> = vec2<i32>(in.clip.xy);
  let depth: f32 = textureLoad(depth_target, texel, 0);

  let view: u32 = light_view();

  // The lights per cluster and overdraw debug views count without the sun.
  if (depth <= 0.0 || view == LIGHT_VIEW_LIGHTS_PER_CLUSTER || view == LIGHT_VIEW_OVERDRAW) {
    return SunSplitTargets(vec4<f32>(0.0), vec4<f32>(0.0), vec4<f32>(0.0));
  }

  let position: vec3<f32> = camera_view_position(in.clip.xy, depth);
  let normal: vec3<f32> = octahedral_decode(textureLoad(normal_target, texel, 0).xy);
  let material: vec4<f32> = textureLoad(material_target, texel, 0);

  // Cascades debug view: the pixel's cascade counted from one, zero past them all, and the visible share of the sun,
  // for self-lit surfaces too. No debug view is resolved temporally, so the dithered pipeline goes without it.
  if (!IS_SUN_CASCADE_DITHERED && view == LIGHT_VIEW_CASCADES) {
    let world: vec3<f32> = (transpose(camera.view) * vec4<f32>(position, 0.0)).xyz + camera.position.xyz;
    let world_normal: vec3<f32> = normalize((transpose(camera.view) * vec4<f32>(normal, 0.0)).xyz);
    let cascade: u32 = sun_cascade(shadows, world);
    let order: f32 = select(0.0, f32(cascade) + 1.0, cascade < shadows.count);
    let seen: f32 = sun_shadow(sun_maps_cascades, shadow_compare, shadows, world,
      world_normal, dot(normal, lighting.to_sun.xyz), world_plane(texel, in.clip.xy, position), 0u);

    return SunSplitTargets(vec4<f32>(order, seen, 0.0, 0.0), vec4<f32>(0.0), vec4<f32>(0.0));
  }

  // A self-lit surface is filled with its own light, to which the local lights add: a bright one fills sixteen in
  // colour and specular, a dim one fills one in colour alone. The fill uses a lamp's scale, with the key light's gain
  // where the light is summed (`authored_local_scale`), so the sum converted back to display-encoded units gives the
  // authored fill.
  if (has_gbuffer_flag(material.a, GBUFFER_FLAG_EMISSIVE)) {
    let scale: f32 = select(local_light_scale(lighting), authored_local_scale(lighting), is_light_summed(lighting));
    let fill: f32 = material.y * EMISSIVE_LIGHT * scale;
    let specular: f32 = select(0.0, fill, material.y >= 1.0);

    return SunSplitTargets(vec4<f32>(vec3<f32>(fill), specular), vec4<f32>(0.0), vec4<f32>(0.0));
  }

  let to_light: vec3<f32> = lighting.to_sun.xyz;
  let world: vec3<f32> = (transpose(camera.view) * vec4<f32>(position, 0.0)).xyz + camera.position.xyz;
  let world_normal: vec3<f32> = normalize((transpose(camera.view) * vec4<f32>(normal, 0.0)).xyz);
  // Contact shadows are read directly at the frame's size, or upsampled by depth from half size, marched at the texel
  // of each 2x2 named by the phase. A single lit texel is bound where none are drawn.
  var contacted: f32 = 1.0;

  if (all(textureDimensions(contact_shadows) >= vec2<u32>(camera.viewport.xy))) {
    contacted = textureLoad(contact_shadows, vec2<i32>(in.clip.xy), 0).x;
  } else {
    contacted = upsampled_occlusion(contact_shadows, floor(in.clip.xy) - vec2<f32>(contact.phase), -position.z);
  }
  // The sun term of terrain and of a marched steep surface is the parallax occlusion's self-shadow, 1 where nothing is
  // marched.
  let is_marched: bool =
    has_gbuffer_flag(material.a, GBUFFER_FLAG_TERRAIN) || has_gbuffer_flag(material.a, GBUFFER_FLAG_RELIEF);
  let relief: f32 = select(1.0, material.y, is_marched);
  var seen: f32;
  var nearest: u32 = 0u;

  if (IS_SUN_CASCADE_DITHERED && !is_traced) {
    nearest = dithered_sun_cascade(shadows, world, gradient_noise(in.clip.xy + contact.noise));
  }

  if (is_traced) {
    seen = textureLoad(sun_traced, texel, 0).x;
  } else if (has_gbuffer_flag(material.a, GBUFFER_FLAG_GRASS)) {
    seen = grass_sun_shadow(sun_maps_cascades, shadow_compare, shadows, world,
      world_normal, dot(normal, to_light), nearest);
  } else if (has_gbuffer_flag(material.a, GBUFFER_FLAG_PLANT)) {
    seen = plant_sun_shadow(sun_maps_cascades, shadow_compare, shadows, world,
      world_normal, dot(normal, to_light), nearest);
  } else {
    seen = sun_shadow(sun_maps_cascades, shadow_compare, shadows, world, world_normal,
      dot(normal, to_light), world_plane(texel, in.clip.xy, position), nearest);
  }

  // Take the lesser of the shadow and the contact shadow: both see the casters near a pixel, and a product would darken
  // a soft edge twice.
  let shadow: f32 = min(seen, contacted) * relief;

  // Foliage lets the sun through from behind.
  var through: vec3<f32> = vec3<f32>(0.0);

  if (lighting.flora.x > 0.5 && has_gbuffer_flag(material.a, GBUFFER_FLAG_FLORA)) {
    through = flora_through(lighting, -camera_view_ray(position), to_light, normal);
  }

  if (!is_split) {
    // The material's terms for the sun.
    let lit: vec4<f32> = light_terms(material_lut, lut_sampler, to_light, normal, camera_view_ray(position), material.z);

    return SunSplitTargets(vec4<f32>(lighting.sun.rgb * lit.x + through, lighting.sun.w * lit.y) * shadow,
      vec4<f32>(shadow), vec4<f32>(0.0));
  }

  // Surface of the shared BRDF, with the water film of the wet surface and the wet reach. Combine scales its specular
  // by the strength of a puddle's reflections.
  let stored: vec4<f32> = textureLoad(albedo_target, texel, 0);
  let wet: vec4<f32> = load_frame_target(wet_surface, texel);
  let to_eye: vec3<f32> = -camera_view_ray(position);
  let surface: BrdfSurface = brdf_surface(brdf_table,
    gbuffer_surface_material(normal_target, depth_target, texel, vec4<f32>(authored_colour(stored.rgb), stored.a),
      material, wet, load_frame_target(wet_reach, texel), 1.0, true),
    dot(normal, to_eye));
  let specular: vec3<f32> = lighting.sun.rgb * PI * surface.specular_weight *
    sun_glint(normal, to_eye, to_light, surface.roughness, surface.head_on) *
    multiple_scattering(surface.head_on, surface.white);

  return SunSplitTargets(vec4<f32>(lighting.sun.rgb * saturate(dot(normal, to_light)) + through, 0.0) * shadow,
    vec4<f32>(shadow), vec4<f32>(specular * shadow, 0.0));
}
