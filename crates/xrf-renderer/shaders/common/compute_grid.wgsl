// Returns the flat index of an invocation of a dispatch laid out in rows of workgroups (`ComputeGrid`). A row holds as
// many as the device allows in one dimension, and larger counts continue in the next row.

fn compute_index(id: vec3<u32>, groups: vec3<u32>, workgroup: u32) -> u32 {
  return id.x + id.y * groups.x * workgroup;
}
