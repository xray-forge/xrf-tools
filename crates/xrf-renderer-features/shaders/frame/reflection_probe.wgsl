#import "common/camera"
#import "common/scene_light"
#import "common/octahedral"
#import "common/lighting"
#import "common/fog_colour"
#import "common/image_based_lighting"
#import "common/sky_box"
#import "common/sky_clouds"

// Lights one face of the reflection probe into the first mip of the prefiltered cube. The level's static scene around
// the camera is drawn into a G-buffer and lit as the frame lights a surface: the sky's light by its baked visibility,
// the sun by the baked sun factor, and fog. The sky's light goes where nothing is drawn. The later mips blur this one
// by roughness.
//
// Alpha holds each texel's metres from the camera, zero for the sky, which a reflection uses to aim at the point its
// ray would meet (`reflection_probe_direction`). Reflections that meet nothing on the screen read the cube.

// The face's G-buffer, the material table, the sky's cubes, clouds and samplers, the lighting, the exposure, the face's
// settings and the cube's first mip.
#import "generated/frame/reflection_probe"

// G-buffer texels averaged per cube texel, on each side.
const BOX: u32 = 2u;

// Returns the light of a G-buffer texel in `layer` of the arrays, lit and fogged, with its metres from the camera in
// `w`, or the sky's light and zero where nothing is drawn.
fn lit_texel(texel: vec2<i32>, layer: i32, direction: vec3<f32>, scale: f32) -> vec4<f32> {
  let depth: f32 = textureLoad(depth_target, texel, layer, 0);

  if (depth <= 0.0) {
    // Scaled by the pictures' share, as the frame shows its sky, and as the prefiltered sky holds it (`sky_reflected`).
    return vec4<f32>(sky_radiance(direction, lighting, sky_cube_0, sky_cube_1, sky_clamp, sky_clouds_0, sky_clouds_1,
      sky_repeat, scale) * picture_share(lighting) * lighting.sky_reflected.rgb, 0.0);
  }

  let stored: vec4<f32> = textureLoad(albedo_target, texel, layer, 0);
  let albedo: vec4<f32> = vec4<f32>(authored_colour(stored.rgb), stored.a);
  let material: vec4<f32> = textureLoad(material_target, texel, layer, 0);
  let normal: vec3<f32> = octahedral_decode(textureLoad(normal_target, texel, layer, 0).xy);
  let position: vec3<f32> = camera_view_position(vec2<f32>(texel) + 0.5, depth);
  let rotation: mat3x3<f32> = transpose(mat3x3<f32>(camera.view[0].xyz, camera.view[1].xyz, camera.view[2].xyz));
  let normal_world: vec3<f32> = normalize(rotation * normal);
  let to_point_world: vec3<f32> = normalize(rotation * position);
  let height: f32 = camera.position.y + (rotation * position).y;
  // The sun by the baked sun factor, without its specular, since a probe's texel is read blurred.
  let sun: vec3<f32> = lighting.sun.rgb * max(dot(normal_world, settings.to_sun.xyz), 0.0) * material.y;
  let lit: vec3<f32> = image_based_lighting(lighting, material_lut, lut_sampler, sky_environment_0, sky_environment_1,
    sky_clamp, albedo, vec4<f32>(sun, 0.0), normal_world, to_point_world, material.z, material.x, vec3<f32>(1.0));
  let fog: f32 = select(0.0, fog_amount_at(lighting, position, height), lighting.fog_color.w > 0.5);

  // Stored as light in display-encoded units, like the sky's, since the cube outlasts the frame it was lit in.
  return vec4<f32>(fog_mixed(lighting, lit, fog_color_at(lighting, position, to_point_world, height), fog) /
    light_scale(lighting), length(position));
}

@compute @workgroup_size(8, 8, 1)
fn cs_resolve(@builtin(global_invocation_id) invocation: vec3<u32>) {
  if (any(invocation.xy >= settings.region.zw)) {
    return;
  }

  let id: vec2<u32> = settings.region.xy + invocation.xy;
  let size: u32 = u32(settings.face.y);

  let face: u32 = u32(settings.face.x);
  let drawn: u32 = u32(settings.face.z);
  let layer: i32 = i32(settings.face.w);
  let scale: f32 = picture_exposure(lighting, exposure);
  let direction: vec3<f32> = cube_face_direction(face, (vec2<f32>(id) + 0.5) / f32(size));
  let first: vec2<i32> = vec2<i32>(id * BOX);
  var sum: vec3<f32> = vec3<f32>(0.0);
  // Keep the nearest distance of the box, so a thin trunk over the sky keeps its own.
  var nearest: f32 = 0.0;

  for (var y: u32 = 0u; y < BOX; y++) {
    for (var x: u32 = 0u; x < BOX; x++) {
      let texel: vec2<i32> = min(first + vec2<i32>(i32(x), i32(y)), vec2<i32>(i32(drawn) - 1));
      let lit: vec4<f32> = lit_texel(texel, layer, direction, scale);

      sum += lit.rgb;
      nearest = select(nearest, lit.w, lit.w > 0.0 && (nearest <= 0.0 || lit.w < nearest));
    }
  }

  textureStore(faces, vec2<i32>(id), i32(face), vec4<f32>(sum / f32(BOX * BOX), nearest));
}
