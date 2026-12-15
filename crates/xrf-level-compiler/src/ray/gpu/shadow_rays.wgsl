// How much light each of a batch of shadow rays lets through, by the batch's rules (`RayGpuTracer::trace`), each traced
// through the ray model of `ray_scene.wgsl`.
//
// The rays come as the plans describe them (`RayGroup`): a directional light's packet, made here from its points'
// origins, a workgroup a packet; and single rays, made on the CPU to the last bit.

struct Packet {
  // The direction toward the light.
  toward: vec3<f32>,
  lift: f32,
  // Its points by bit, their origins from `first_origin`; its rays' transmittances from `first_ray`.
  facing: array<u32, 8>,
  first_origin: u32,
  first_ray: u32,
  range: f32,
  _pad: u32,
}

struct Single {
  origin: vec3<f32>,
  range: f32,
  direction: vec3<f32>,
  // Where its transmittance goes.
  index: u32,
  // The skip code of the face it passes.
  skip: u32,
  _pad0: u32,
  _pad1: u32,
  _pad2: u32,
}

struct Batch {
  packets: u32,
  singles: u32,
  // `RULE_*` bits.
  rules: u32,
  _pad: u32,
}

@group(1) @binding(0) var<storage, read> packets: array<Packet>;
// Where each point's rays start, lifted off it.
@group(1) @binding(1) var<storage, read> origins: array<vec4<f32>>;
@group(1) @binding(2) var<storage, read> singles: array<Single>;
@group(1) @binding(3) var<storage, read_write> transmittances: array<f32>;
@group(1) @binding(4) var<uniform> batch: Batch;

// Lanes a packet's workgroup runs, a lane a point: one for each bit of a packet's `facing` (`RayGroup::FACING_WORDS`),
// room for a detail slot's 225; and a single rays' workgroup (`RayGpuTracer::SINGLE_LANES`).
const PACKET_LANES: u32 = 256u;
const SINGLE_LANES: u32 = 64u;

@compute @workgroup_size(PACKET_LANES)
fn cs_packets(@builtin(workgroup_id) group: vec3<u32>, @builtin(local_invocation_index) point: u32) {
  if (group.x >= batch.packets) {
    return;
  }

  let packet: Packet = packets[group.x];
  let word: u32 = point / 32u;
  let bit: u32 = 1u << (point % 32u);

  if (word >= 8u || (packet.facing[word] & bit) == 0u) {
    return;
  }

  // The ray's place among the packet's: how many facing points come before this one.
  var rank: u32 = countOneBits(packet.facing[word] & (bit - 1u));

  for (var before: u32 = 0u; before < word; before++) {
    rank += countOneBits(packet.facing[before]);
  }

  // No lift leaves the origin's own floats, as the CPU makes it.
  let start: vec3<f32> = origins[packet.first_origin + point].xyz;
  let origin: vec3<f32> = select(start + packet.toward * packet.lift, start, packet.lift == 0.0);

  transmittances[packet.first_ray + rank] = trace(origin, packet.toward, packet.range, NO_SKIP, batch.rules);
}

@compute @workgroup_size(SINGLE_LANES)
fn cs_singles(@builtin(global_invocation_id) id: vec3<u32>) {
  if (id.x >= batch.singles) {
    return;
  }

  let single: Single = singles[id.x];

  transmittances[single.index] = trace(single.origin, single.direction, single.range, single.skip, batch.rules);
}
