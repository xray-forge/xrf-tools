// The frame as it stands before the water, copied for the refractive water to refract and reflect where any of it
// draws this frame (`frame/water_indirect`), texel for texel.

#import "common/fullscreen"
#import "generated/frame/water_scene_copy"

@fragment
fn fs_water_scene_copy(in: FullscreenVarying) -> @location(0) vec4<f32> {
  return textureLoad(scene, vec2<i32>(in.clip.xy), 0);
}
