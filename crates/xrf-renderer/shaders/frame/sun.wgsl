#import "common/camera"
#import "common/octahedral"
#import "common/lighting"
#import "common/hmodel"
#import "common/fullscreen"
#import "common/sun_shadow"
#import "common/screen_plane"
#import "common/occlusion"
#import "common/scene_light"
#import "common/brdf"
#import "common/reflection_trace"

// `accum_sun`: the sun at every drawn pixel, `Ldynamic_color * plight_infinity(m, P, N, L)`, times how much of it
// reaches the pixel through the cascades' maps, or, traced, what the sun's traced shadow saw there, and past what its
// contact shadows found. Diffuse in colour, specular in alpha, into the light the frame accumulates; and beside it how
// much of the sun reaches the pixel, which combine's glint on a wet surface's water film is shadowed by. At the
// anchored levels (`fs_sun_split`) by the one BRDF instead: Lambert's cosine into the light, and GGX's coloured
// specular, widened by the sun's disc (`sun_glint`), into a specular target of its own.

#import "generated/frame/sun"

// The sun's light at a pixel, and how much of the sun reaches it.
struct SunTargets {
  @location(0) light: vec4<f32>,
  @location(1) seen: vec4<f32>,
};

// The same, and the coloured specular split from the light.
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

// The plane a drawn pixel's surface lies in, in world space, from the depth about it: the receiver the sun's cascades
// are compared against, which a bumped G-buffer normal would tilt by its bumps.
fn world_plane(texel: vec2<i32>, pixel: vec2<f32>, position: vec3<f32>) -> vec3<f32> {
  let plane: vec3<f32> = screen_plane_normal(depth_target, texel, pixel, position);

  return normalize((transpose(camera.view) * vec4<f32>(plane, 0.0)).xyz);
}

// The sun's light at a pixel, its shadow the cascades' or, `is_traced`, the traced shadow's; the engine's, or, where
// `is_split`, the one BRDF's diffuse and coloured specular.
fn light_sun(in: FullscreenVarying, is_traced: bool, is_split: bool) -> SunSplitTargets {
  let texel: vec2<i32> = vec2<i32>(in.clip.xy);
  let depth: f32 = textureLoad(depth_target, texel, 0);

  let view: u32 = light_view();

  // The lamps' and the overdraw's views keep the sun out of what they count.
  if (depth <= 0.0 || view == LIGHT_VIEW_LIGHTS_PER_CLUSTER || view == LIGHT_VIEW_OVERDRAW) {
    return SunSplitTargets(vec4<f32>(0.0), vec4<f32>(0.0), vec4<f32>(0.0));
  }

  let position: vec3<f32> = camera_view_position(in.clip.xy, depth);
  let normal: vec3<f32> = octahedral_decode(textureLoad(normal_target, texel, 0).xy);
  let material: vec4<f32> = textureLoad(material_target, texel, 0);

  // The cascades' view: the cascade the pixel reads, from one, none past them all, and how much of the sun it lets
  // through there, self-lit surfaces alike.
  if (view == LIGHT_VIEW_CASCADES) {
    let world: vec3<f32> = (transpose(camera.view) * vec4<f32>(position, 0.0)).xyz + camera.position.xyz;
    let world_normal: vec3<f32> = normalize((transpose(camera.view) * vec4<f32>(normal, 0.0)).xyz);
    let cascade: u32 = sun_cascade(shadows, world);
    let order: f32 = select(0.0, f32(cascade) + 1.0, cascade < shadows.count);
    let seen: f32 = sun_shadow(sun_maps_cascades, shadow_compare, shadows, world,
      world_normal, dot(normal, lighting.to_sun.xyz), world_plane(texel, in.clip.xy, position));

    return SunSplitTargets(vec4<f32>(order, seen, 0.0, 0.0), vec4<f32>(0.0), vec4<f32>(0.0));
  }

  // A self-lit surface's light is filled with its own, which the local lights then add to: `accum_emissive` fills
  // sixteen in colour and specular, `accum_emissivel` one in colour alone. Written at the scale a lamp is, the key
  // light's gain with it where the light is summed (`authored_local_scale`), so the sum taken back to the engine's units
  // reads the engine's fill; without the gain a dim key light's frame read it as one over the gain, and a self-lit
  // surface's colour washed out to white.
  if (has_gbuffer_flag(material.a, GBUFFER_FLAG_EMISSIVE)) {
    let scale: f32 = select(local_light_scale(lighting), authored_local_scale(lighting), is_light_summed(lighting));
    let fill: f32 = material.y * EMISSIVE_LIGHT * scale;
    let specular: f32 = select(0.0, fill, material.y >= 1.0);

    return SunSplitTargets(vec4<f32>(vec3<f32>(fill), specular), vec4<f32>(0.0), vec4<f32>(0.0));
  }

  let to_light: vec3<f32> = lighting.to_sun.xyz;
  let world: vec3<f32> = (transpose(camera.view) * vec4<f32>(position, 0.0)).xyz + camera.position.xyz;
  let world_normal: vec3<f32> = normalize((transpose(camera.view) * vec4<f32>(normal, 0.0)).xyz);
  // Marched at the frame's size and read where it is, or at half from the texel of each two by two its phase names and
  // brought up by depth; a single lit texel stands in where none are drawn.
  var contacted: f32 = 1.0;

  if (all(textureDimensions(contact_shadows) >= vec2<u32>(camera.viewport.xy))) {
    contacted = textureLoad(contact_shadows, vec2<i32>(in.clip.xy), 0).x;
  } else {
    contacted = upsampled_occlusion(contact_shadows, floor(in.clip.xy) - vec2<f32>(contact.phase), -position.z);
  }
  // Terrain's and a marched steep surface's own sun term is what the parallax occlusion keeps from its hollows, one
  // where none marches it.
  let is_marched: bool =
    has_gbuffer_flag(material.a, GBUFFER_FLAG_TERRAIN) || has_gbuffer_flag(material.a, GBUFFER_FLAG_RELIEF);
  let relief: f32 = select(1.0, material.y, is_marched);
  var seen: f32;

  if (is_traced) {
    seen = textureLoad(sun_traced, texel, 0).x;
  } else if (has_gbuffer_flag(material.a, GBUFFER_FLAG_GRASS)) {
    seen = grass_sun_shadow(sun_maps_cascades, sun_statics, shadow_compare, shadows, world,
      world_normal, dot(normal, to_light));
  } else if (has_gbuffer_flag(material.a, GBUFFER_FLAG_PLANT)) {
    seen = plant_sun_shadow(sun_maps_cascades, sun_statics, shadow_compare, shadows, world,
      world_normal, dot(normal, to_light));
  } else {
    seen = sun_shadow(sun_maps_cascades, shadow_compare, shadows, world, world_normal,
      dot(normal, to_light), world_plane(texel, in.clip.xy, position));
  }

  // The lesser of the cascades' or the traced ray's share and the contact shadows': both see the casters near a pixel,
  // and multiplied, a soft edge both draw darkened twice, a band under a rail on a sunlit hull.
  let shadow: f32 = min(seen, contacted) * relief;

  // Foliage passes the sun through from behind.
  var through: vec3<f32> = vec3<f32>(0.0);

  if (lighting.flora.x > 0.5 && has_gbuffer_flag(material.a, GBUFFER_FLAG_FLORA)) {
    through = flora_through(lighting, -camera_view_ray(position), to_light, normal);
  }

  if (!is_split) {
    // `plight_infinity`'s terms.
    let lit: vec4<f32> = light_terms(material_lut, lut_sampler, to_light, normal, camera_view_ray(position), material.z);

    return SunSplitTargets(vec4<f32>(lighting.sun.rgb * lit.x + through, lighting.sun.w * lit.y) * shadow,
      vec4<f32>(shadow), vec4<f32>(0.0));
  }

  // The one BRDF over the surface as every path takes it, its water film from the wet surface and the wet reach.
  // todo: Give foliage a thin surface's specular and transmission in place of the lobe its turned normals take.
  let stored: vec4<f32> = textureLoad(albedo_target, texel, 0);
  let wet: vec4<f32> = load_frame_target(wet_surface, texel);
  let to_eye: vec3<f32> = -camera_view_ray(position);
  let surface: BrdfSurface = brdf_surface(brdf_table,
    surface_material(vec4<f32>(authored_colour(stored.rgb), stored.a), material.z,
      water_film(wet, load_frame_target(wet_reach, texel)),
      wet.a + surface_variance(normal_target, depth_target, texel, wet.g), true),
    dot(normal, to_eye));
  let specular: vec3<f32> = lighting.sun.rgb * PI * surface.shadowing *
    sun_glint(normal, to_eye, to_light, surface.roughness, surface.head_on) *
    multiple_scattering(surface.head_on, surface.white);

  return SunSplitTargets(vec4<f32>(lighting.sun.rgb * saturate(dot(normal, to_light)) + through, 0.0) * shadow,
    vec4<f32>(shadow), vec4<f32>(specular * shadow, 0.0));
}
