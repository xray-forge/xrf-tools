// Traces the AI map's corner rays through the ray model of `ray_scene.wgsl` and writes the share of light each lets
// through (`AiCoverGpuTracer`).
//
// A workgroup traces some of one node's rays from one height, a ray per lane. The CPU computes each ray's direction and
// range once for both heights, so they are bit-exact.

struct Group {
  // Origin of the rays.
  origin: vec3<f32>,
  first_target: u32,
  target_count: u32,
  // Index of the first ray's transmittance.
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

// Most rays in a group, `AiCoverGpuGroup::MOST_RAYS`.
const GROUP_LANES: u32 = 64u;

// Workgroups in a dispatch's row (`RayGpuScene::MOST_WORKGROUPS`), and the rays' `RULE_*` bits.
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
