// Returns the flat index of an invocation of a dispatch laid out in rows of workgroups (`ComputeGrid`). A row holds as
// many as the device allows in one dimension, and larger counts continue in the next row.

fn compute_index(id: vec3<u32>, groups: vec3<u32>, workgroup: u32) -> u32 {
  return id.x + id.y * groups.x * workgroup;
}

// Workgroups in a full row of an indirect dispatch: the D3D12 limit of one dimension, and the least Vulkan guarantees.
const INDIRECT_ROW: u32 = 65535u;

// Returns the rows of an indirect dispatch of `groups` workgroups, as its first two arguments. `indirect_index` reads
// them back.
fn indirect_rows(groups: u32) -> vec2<u32> {
  return vec2<u32>(min(groups, INDIRECT_ROW), (groups + INDIRECT_ROW - 1u) / INDIRECT_ROW);
}

// Returns the flat index of an invocation of an indirect dispatch laid out by `indirect_rows`. Such a dispatch must not
// read `num_workgroups`, which is 0 on D3D12 where wgpu does not check the arguments.
fn indirect_index(id: vec3<u32>, workgroup: u32) -> u32 {
  return id.x + id.y * INDIRECT_ROW * workgroup;
}
