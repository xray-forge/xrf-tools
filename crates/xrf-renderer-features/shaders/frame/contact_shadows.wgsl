#import "common/camera"
#import "common/octahedral"
#import "common/fullscreen"
#import "common/contact_march"

// Contact shadows towards the sun, at the frame's size or half of it (`stride`). A ray is marched over the frame's
// depth (`common/contact_march`) from each pixel facing the sun, or from one of each 2x2 (`phase`, which changes with
// the noise's frames). It writes the sunlight kept, then the distance along the view, which the sun pass uses to
// upsample a half-size march.

#import "generated/frame/contact_shadows"

// Value where nothing is drawn: lit, at the greatest half float distance.
const NOTHING_DRAWN: vec4<f32> = vec4<f32>(1.0, 65504.0, 0.0, 0.0);

@fragment
fn fs_contact_shadows(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let size: vec2<i32> = vec2<i32>(textureDimensions(depth_target));
  let texel: vec2<i32> = min(vec2<i32>(in.clip.xy) * i32(contact.stride) + vec2<i32>(contact.phase), size - 1);
  let pixel: vec2<f32> = vec2<f32>(texel) + 0.5;
  let depth: f32 = textureLoad(depth_target, texel, 0);

  if (depth <= 0.0) {
    return NOTHING_DRAWN;
  }

  let position: vec3<f32> = camera_view_position(pixel, depth);
  let normal: vec3<f32> = octahedral_decode(textureLoad(normal_target, texel, 0).xy);
  let to_sun: vec3<f32> = contact.to_sun.xyz;

  // The sun does not light a surface facing away.
  if (dot(normal, to_sun) <= 0.0) {
    return vec4<f32>(1.0, -position.z, 0.0, 0.0);
  }

  let plane_normal: vec3<f32> = screen_plane_normal(depth_target, texel, pixel, position);

  // A hit within the thickness counts whole and no step is skipped, as the sun's shadows are tuned for.
  let lit: f32 = contact_lit(depth_target, material_target, contact, pixel, position, plane_normal, to_sun,
    contact.length, 0.0, 0.0, contact.foliage_strength);

  return vec4<f32>(lit, -position.z, 0.0, 0.0);
}
