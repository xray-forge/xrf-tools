#import "grass/records"
#import "generated/grass/ring"

// World slot a ring cell holds for the current camera, and its band, the number of rings out.
struct RingSlot {
  x: i32,
  z: i32,
  band: i32,
};

// Returns the number of cells in the ring: `dm_cache_line` squared.
fn ring_cells() -> u32 {
  let line: u32 = u32(params.reach) * 2u + 1u;

  return line * line;
}

// Returns the slot of `cell` on one axis: `first + ((cell - first) mod line)`, wrapped for a negative `first`.
fn ring_axis(center: i32, line: i32, cell: i32) -> i32 {
  let first: i32 = center - params.reach;

  return first + (((cell - first) % line) + line) % line;
}

// Returns the slot a cell holds, as `cache_Update` places it. Slots wrap round the ring, so a camera step changes only
// the row or column it enters.
fn ring_slot(cell: u32) -> RingSlot {
  let line: i32 = params.reach * 2 + 1;
  let x: i32 = ring_axis(params.center.x, line, i32(cell) % line);
  let z: i32 = ring_axis(params.center.y, line, i32(cell) / line);

  return RingSlot(x, z, max(abs(x - params.center.x), abs(z - params.center.y)));
}

// Returns whether a cell was planted with its current slot under this generation.
fn is_current(cell: u32, slot: RingSlot) -> bool {
  let key: u32 = cell * GRASS_KEY_WORDS;

  return keys[key] == bitcast<u32>(slot.x) && keys[key + 1u] == bitcast<u32>(slot.z)
    && keys[key + 2u] == params.generation;
}

// Current cell as the cull reads it: its slot's middle in the engine's space, its squared distance from the eye, its
// shape, and its tufts' size share, from 1 at the eye to 0 at `dm_fade` by squared distance.
struct RingCell {
  center: vec3<f32>,
  distance: f32,
  shrink: f32,
  ground: vec4<f32>,
}

fn ring_cell(cell: u32, slot: RingSlot) -> RingCell {
  let ground: vec4<f32> = shapes[cell];
  let center: vec3<f32> =
    vec3<f32>((f32(slot.x) + 0.5) * GRASS_SLOT_METERS, ground.x, (f32(slot.z) + 0.5) * GRASS_SLOT_METERS);
  // Under an orthographic lens (`eye.w` 0) distance is measured flat and no tuft shrinks, so a level map's tiles match.
  let is_flat: bool = params.eye.w < 0.5;
  let offset: vec3<f32> = (params.eye.xyz - center) * vec3<f32>(1.0, select(1.0, 0.0, is_flat), 1.0);
  let distance: f32 = dot(offset, offset);
  let fade_limit: f32 = params.fade * params.fade;
  let shrink: f32 = select(1.0 - select((distance - 1.0) / (fade_limit - 1.0), 0.0, distance < 1.0), 1.0, is_flat);

  return RingCell(center, distance, shrink, ground);
}

// Returns a cached tuft's look in `cell`: its shrunk size, its slot's hemisphere and sun, and its wave (0 to 2) with
// its packed ground normal in one float, which holds both exactly.
//
// The size is 0 where the screen area is under `r_ssaDISCARD`. The wave is 0 under 16 times that area, where the engine
// stops waving a tuft.
fn ring_tuft_look(cell: RingCell, kept: vec4<f32>) -> vec4<f32> {
  let model: GrassModel = models[u32(kept.y)];
  let shrunk: f32 = kept.x * params.height * cell.shrink;
  let area: f32 = shrunk * shrunk * model.shape.z * model.shape.z / max(cell.distance, 0.0001);

  if (area < params.discard_below) {
    return vec4<f32>(0.0);
  }

  let is_waving: bool = model.is_waving > 0.5 && area > params.discard_below * 16.0;

  return vec4<f32>(shrunk, cell.ground.z, cell.ground.w, select(0.0, kept.z, is_waving) + 4.0 * kept.w);
}
