// How much light each of a batch of the AI map's corner rays lets through (`AiCoverGpuTracer`), traced through the ray
// model of `ray_scene.wgsl`.
//
// A workgroup traces some of one node's rays from one height, a lane a ray. Each ray's direction and range come from the
// CPU to the last bit, once for both heights.

struct Group {
  // Where the rays leave the node.
  origin: vec3<f32>,
  first_target: u32,
  target_count: u32,
  // Where its first ray's transmittance goes.
  first_ray: u32,
  _pad0: u32,
  _pad1: u32,
}

struct Aim {
  direction: vec3<f32>,
  range: f32,
}

@group(1) @binding(0) var<storage, read> groups: array<Group>;
@group(1) @binding(1) var<storage, read> aims: array<Aim>;
@group(1) @binding(2) var<storage, read_write> transmittances: array<f32>;

// `AiCoverGpuGroup::MOST_RAYS`.
const GROUP_LANES: u32 = 64u;

// `RayGpuScene::MOST_WORKGROUPS`, a dispatch's row, and the rays' `RULE_*` bits.
override ROW: u32;
override RULES: u32;

@compute @workgroup_size(GROUP_LANES)
fn cs_covers(@builtin(workgroup_id) id: vec3<u32>, @builtin(local_invocation_index) lane: u32) {
  let group: Group = groups[id.y * ROW + id.x];

  if (lane >= group.target_count) {
    return;
  }

  let aim: Aim = aims[group.first_target + lane];

  transmittances[group.first_ray + lane] = trace(group.origin, aim.direction, aim.range, NO_SKIP, RULES);
}
