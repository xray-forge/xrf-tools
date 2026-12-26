enable wgpu_binding_array;

#import "frame/light_tiles"
#import "generated/frame/light_tiles"
#import "frame/light_selection"
#import "common/scene_light"
#import "common/hmodel"
#import "common/brdf"
#import "common/reflection_trace"
#import "generated/frame/light_visibility"

// Adds every local light that reaches a pixel, as the engine's `accum_omni` and `accum_spot` do:
// `Ldynamic_color * plight_local(m, P, N) * lightmap * shadow`. A spot's `lightmap` is its projector. Diffuse goes to
// colour and specular to alpha, on top of the sun's. Shadows and contact shadows come from the light's slot in the
// output of `frame/light_visibility`.
//
// At the anchored levels (`fs_lights_split`) one BRDF is used instead: Lambert's cosine into the light target, and
// GGX's coloured specular into the specular target.

@group(2) @binding(0) var textures: binding_array<texture_2d<f32>>;
@group(2) @binding(1) var texture_sampler: sampler;

// Whether contact shadows are marched towards the lights, which changes how slots are assigned.
override CONTACT_MARCHED: bool = true;

// Returns the visible share of the light in a visibility slot.
fn slot_visibility(texel: vec2<i32>, slot: u32) -> f32 {
  return textureLoad(light_visibility, texel, slot / VISIBILITY_LAYER_SLOTS, 0)[slot % VISIBILITY_LAYER_SLOTS];
}

// Sum of the lights at a pixel, and its separate coloured specular.
struct LightsSplitTargets {
  @location(0) light: vec4<f32>,
  @location(1) specular: vec4<f32>,
};

// A listed tile's quad, an instance a tile.
@vertex
fn vs_light_tiles(@builtin(vertex_index) vertex: u32, @builtin(instance_index) instance: u32) -> FullscreenVarying {
  let size: vec2<f32> = camera.viewport.xy;
  let first: vec2<f32> = vec2<f32>(screen_tile(light_tiles[instance]) * LIGHT_TILE);

  return screen_tile_vertex(vertex, vec4<f32>(first, min(first + f32(LIGHT_TILE), size)), size, 0.0);
}

@fragment
fn fs_lights(in: FullscreenVarying) -> @location(0) vec4<f32> {
  return light_lights(in, false).light;
}

@fragment
fn fs_lights_split(in: FullscreenVarying) -> LightsSplitTargets {
  return light_lights(in, true);
}

// Sums every light at a pixel with the engine's terms, or with the shared BRDF, diffuse and coloured specular apart,
// when `is_split`.
fn light_lights(in: FullscreenVarying, is_split: bool) -> LightsSplitTargets {
  let texel: vec2<i32> = vec2<i32>(in.clip.xy);
  let depth: f32 = textureLoad(depth_target, texel, 0);

  let view: u32 = light_view();

  // Skip a pixel with nothing drawn, whose depth gives no point. Discarding instead of adding zero spares the blend a
  // read and a write. The cascades and overdraw debug views show no lamps.
  if (depth <= 0.0 || lights.count == 0u || view == LIGHT_VIEW_CASCADES || view == LIGHT_VIEW_OVERDRAW) {
    discard;
  }

  let threshold: f32 = textureLoad(light_threshold, threshold_texel(texel, textureDimensions(light_threshold)), 0).r;
  let pixel: LitPixel = lit_pixel_by(in.clip.xy, texel, depth, select(0u, contact.lights, CONTACT_MARCHED),
    threshold);

  // The lights per cluster debug view writes the cluster's count; the sun leaves the target at zero.
  if (view == LIGHT_VIEW_LIGHTS_PER_CLUSTER) {
    return LightsSplitTargets(vec4<f32>(f32(counts[pixel.cluster]), 0.0, 0.0, 0.0), vec4<f32>(0.0));
  }
  let material_texel: vec4<f32> = textureLoad(material_target, texel, 0);
  let slice: f32 = material_texel.z;
  // Foliage is lit as if facing each light, since light passes through its leaves.
  let is_flora: bool = has_gbuffer_flag(material_texel.a, GBUFFER_FLAG_FLORA);
  let to_eye: vec3<f32> = -camera_view_ray(pixel.position);
  var slot: u32 = 0u;
  var contacted: u32 = 0u;
  var total: vec4<f32> = vec4<f32>(0.0);
  var specular: vec3<f32> = vec3<f32>(0.0);
  // Surface of the shared BRDF, with the water film of the wet surface and the wet reach.
  var surface: BrdfSurface = BrdfSurface(1.0, vec3<f32>(0.0), 1.0, 1.0);

  if (is_split) {
    let stored: vec4<f32> = textureLoad(albedo_target, texel, 0);
    let wet: vec4<f32> = load_frame_target(wet_surface, texel);

    surface = brdf_surface(brdf_table,
      surface_material(vec4<f32>(authored_colour(stored.rgb), stored.a), slice,
        water_film(wet, load_frame_target(wet_reach, texel)),
        wet.a + surface_variance(normal_target, depth_target, texel, wet.g), true),
      dot(pixel.normal, to_eye));
  }

  for (var index: u32 = 0u; index < counts[pixel.cluster]; index++) {
    let record: LightRecord = records[items[pixel.cluster * LIGHT_CLUSTER_CAPACITY + index]];
    let light: ReachingLight = reaching_light(pixel, record);

    // Skip a light out of range, or a spot behind its apex or outside its cone.
    if (!is_reaching(record, light)) {
      continue;
    }

    let is_spot: bool = record.axis.w > -1.0;
    let to_light: vec3<f32> = normalize(-light.to_point);
    // Foliage's normal turns towards the light, halfway for a spot or a shadowed omni and fully for an unshadowed one,
    // and its gloss is cut to match.
    let is_unshadowed_omni: bool = !(is_spot || light.is_shadowed);
    let lit_normal: vec3<f32> = select(pixel.normal,
      select(normalize(pixel.normal + to_light), to_light, is_unshadowed_omni), is_flora);
    let flora_gloss: f32 = select(1.0, select(0.5, 0.3, is_unshadowed_omni), is_flora);
    // Light that reaches the pixel: falloff, projector and shadow.
    let share: f32 = light_share(record, light.to_point, is_falloff_inverse_square(), 0.0);
    var projected: vec4<f32> = vec4<f32>(1.0);
    var visible: f32 = 1.0;

    if (is_spot && record.up.w >= 0.0) {
      let projector: u32 = u32(record.up.w);
      let uv: vec2<f32> = projector_uv(record, light.to_point, vec2<f32>(textureDimensions(textures[projector])));
      let sampled: vec4<f32> = textureSampleLevel(textures[projector], texture_sampler, uv, 0.0);

      projected = vec4<f32>(authored_colour(sampled.rgb), sampled.a);
    }

    if (takes_slot(light, take_contact(pixel, light, &contacted))) {
      if (slot < VISIBILITY_SLOTS) {
        visible = slot_visibility(texel, slot);
      }

      slot++;
    }

    if (is_split) {
      let sphere: SphereLight = sphere_light(-light.to_point, sqrt(record.shadow.w), reflect(-to_eye, lit_normal),
        surface.roughness);
      let direct: DirectLight =
        direct_light(lit_normal, to_eye, to_light, sphere, surface.roughness, surface.head_on, surface.white);
      let reach: vec3<f32> = record.color.rgb * share * projected.rgb * visible;

      total += vec4<f32>(reach * direct.diffuse, 0.0);
      specular += reach * direct.specular * surface.shadowing * flora_gloss;
    } else {
      let material: vec4<f32> = light_terms(material_lut, lut_sampler, to_light, lit_normal, -to_eye, slice);

      total += record.color * (vec4<f32>(material.xxx, material.y * flora_gloss) * share * projected * visible);
    }
  }

  if (all(total == vec4<f32>(0.0)) && all(specular == vec3<f32>(0.0))) {
    discard;
  }

  return LightsSplitTargets(total, vec4<f32>(specular, 0.0));
}
