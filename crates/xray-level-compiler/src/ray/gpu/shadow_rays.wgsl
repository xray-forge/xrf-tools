// Traces a batch of shadow rays through the ray model of `ray_scene.wgsl` by the batch's rules and writes the share of
// light each lets through (`RayGpuTracer::trace`).
//
// A directional light's packet takes a workgroup, which makes its rays here from the points' origins (`RayGroup`).
// Single rays are made on the CPU and are bit-exact.

struct Packet {
  // Direction toward the light.
  toward: vec3<f32>,
  lift: f32,
  // Bits of the points that have a ray. Their origins start at `first_origin`, and the rays' transmittances at
  // `first_ray`.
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
  // Index of the ray's transmittance.
  index: u32,
  // Skip code of the face the ray passes.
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
// Ray origin of each point, lifted off its face.
@group(1) @binding(1) var<storage, read> origins: array<vec4<f32>>;
@group(1) @binding(2) var<storage, read> singles: array<Single>;
@group(1) @binding(3) var<storage, read_write> transmittances: array<f32>;
@group(1) @binding(4) var<uniform> batch: Batch;

// Lanes of a packet's workgroup, one for each bit of `facing` (`RayGroup::FACING_WORDS`), enough for a detail slot's
// 225 points; and lanes of a single rays' workgroup (`RayGpuTracer::SINGLE_LANES`).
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

  // Index of the ray in the packet: the number of facing points before this one.
  var rank: u32 = countOneBits(packet.facing[word] & (bit - 1u));

  for (var before: u32 = 0u; before < word; before++) {
    rank += countOneBits(packet.facing[before]);
  }

  // Without a lift the origin keeps its exact floats, as on the CPU.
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
