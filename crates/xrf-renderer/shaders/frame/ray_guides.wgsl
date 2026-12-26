#import "common/camera"
#import "common/scene_light"
#import "common/octahedral"
#import "common/lighting"
#import "common/fullscreen"
#import "common/ray_guides"
#import "common/reflection_trace"

// Guides that DLSS ray reconstruction reads, at the frame's size: the specular albedo (the environment BRDF as combine
// weighs the reflection), the world normal with the roughness in alpha, the hit distances of the reflection ray and of
// the indirect light ray where one is traced, and the linear diffuse albedo that combine lights, zero over the sky.

// The G-buffer, the wet surface, the lighting, and the reflections' trace at its own size: the light each pixel met,
// with the ray's length in alpha, negative where untraced.
#import "generated/frame/ray_guides"

struct RayGuides {
  @location(0) specular_albedo: vec4<f32>,
  @location(1) normals: vec4<f32>,
  @location(2) hit_distance: f32,
  @location(3) diffuse_hit_distance: f32,
  @location(4) diffuse_albedo: vec4<f32>,
};

// Returns the texel under the frame position `clip` in a target of another size.
fn texel_over(clip: vec2<f32>, size: vec2<u32>) -> vec2<i32> {
  return min(vec2<i32>(clip * vec2<f32>(size) / camera.viewport.xy), vec2<i32>(size) - 1);
}

@fragment
fn fs_ray_guides(in: FullscreenVarying) -> RayGuides {
  let texel: vec2<i32> = vec2<i32>(in.clip.xy);
  let depth: f32 = textureLoad(depth_target, texel, 0);

  if (depth <= 0.0) {
    return RayGuides(vec4<f32>(0.0), vec4<f32>(0.0, 0.0, 0.0, 1.0), RAY_GUIDE_FAR_HIT, RAY_GUIDE_FAR_HIT, vec4<f32>(0.0));
  }

  let stored: vec4<f32> = textureLoad(albedo_target, texel, 0);
  let albedo: vec4<f32> = vec4<f32>(authored_colour(stored.rgb), stored.a);
  let material: vec4<f32> = textureLoad(material_target, texel, 0);
  let normal: vec3<f32> = octahedral_decode(textureLoad(normal_target, texel, 0).xy);
  let position: vec3<f32> = camera_view_position(in.clip.xy, depth);
  let wet: vec4<f32> = load_frame_target(wet_surface, texel);
  let facing: f32 = saturate(dot(normal, -normalize(position)));
  let surface: SurfaceMaterial = surface_material(albedo, material.z,
    water_film(wet, load_frame_target(wet_reach, texel)),
    wet.a + surface_variance(normal_target, depth_target, texel, wet.g), is_light_anchored(lighting));
  let roughness: f32 = surface.roughness;
  let head_on: vec3<f32> = surface.head_on;
  let intensity: f32 = select(1.0, lighting.reflections.z, lighting.reflections.x > 0.5);
  let specular: vec3<f32> = environment_brdf(head_on, roughness, facing) * surface.shadowing * intensity;
  let world_normal: vec3<f32> = normalize((transpose(camera.view) * vec4<f32>(normal, 0.0)).xyz);
  // Lengths of the reflection ray and of the indirect light ray, each at its traced size; the latter is zero where it
  // met nothing.
  let met: f32 = textureLoad(traced, texel_over(in.clip.xy, textureDimensions(traced)), 0).a;
  let bounced: f32 = textureLoad(diffuse_hits, texel_over(in.clip.xy, textureDimensions(diffuse_hits)), 0).r;

  return RayGuides(vec4<f32>(specular, 1.0), vec4<f32>(world_normal, roughness), select(RAY_GUIDE_FAR_HIT, met, met >= 0.0),
    select(RAY_GUIDE_FAR_HIT, bounced, bounced > 0.0), vec4<f32>(albedo.rgb, 1.0));
}
