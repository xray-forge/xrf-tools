#import "common/fullscreen"
#import "generated/frame/shadow_tile_restore"

// Restores a tile of the light shadow atlas, the pass's viewport, from the static atlas, before the swaying casters are
// drawn over it.

@fragment
fn fs_restore(@builtin(position) position: vec4<f32>) -> @builtin(frag_depth) f32 {
  return textureLoad(static_atlas, vec2<i32>(position.xy), 0);
}
