#import "common/froxel"

// Integrates the froxels front to back along the view. Each output texel holds the light scattered up to its far edge,
// dimmed by the air in front, and the share of the background still visible.

#import "generated/frame/froxel_integrate"

@compute @workgroup_size(8, 8, 1)
fn cs_froxel_integrate(@builtin(global_invocation_id) id: vec3<u32>) {
  let size: vec3<u32> = vec3<u32>(froxels.size.xyz);

  if (any(id.xy >= size.xy)) {
    return;
  }

  var gathered: vec3<f32> = vec3<f32>(0.0);
  var shown: f32 = 1.0;

  for (var slice: u32 = 0u; slice < size.z; slice++) {
    let near: f32 = froxel_depth(froxels, f32(slice) / f32(size.z));
    let far: f32 = froxel_depth(froxels, f32(slice + 1u) / f32(size.z));
    let froxel: vec4<f32> = textureLoad(froxel_scattered, vec3<u32>(id.xy, slice), 0);
    let thickness: f32 = max(froxel.a, 1e-5);
    let through: f32 = exp(-thickness * (far - near));

    // Light scattered over the froxel's depth, dimmed by its own air.
    gathered += shown * froxel.rgb * (1.0 - through) / thickness;
    shown *= through;
    textureStore(froxel_integrated, vec3<u32>(id.xy, slice), vec4<f32>(gathered, shown));
  }
}
