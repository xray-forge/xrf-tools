// Copies the frame before the water, texel for texel, for the refractive water to refract and reflect (`static/water`).

#import "common/fullscreen"
#import "generated/frame/water_scene_copy"

@fragment
fn fs_water_scene_copy(in: FullscreenVarying) -> @location(0) vec4<f32> {
  return textureLoad(scene, vec2<i32>(in.clip.xy), 0);
}
