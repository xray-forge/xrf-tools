#import "common/compute_grid"
#import "grass/card_thinning"
#import "grass/puddles"
#import "grass/ring"
#import "grass/tuft"
#import "generated/grass/cards"

// Builds the grass's cards, the triangles that cast its shadows, for every ring tuft within `card_reach` metres of the
// eye, in the view or not.
//
// A card stands, sways and bends as the grass draw does this frame. An acceleration structure is built over the cards
// where the view traces its light (`GrassCards`), and `grass/card_shadow.wgsl` draws them into the sun's nearest
// cascades where those shadow the frame. Each tuft shrinks to its foot over the last `card_fade` metres of the reach.
// An unwritten triangle has NaN in every corner's `x`, which the build and the draw skip.
//
// Triangles are ordered by window cell, then by tuft. `cs_count_cards`, `cs_sum_cards` and `cs_expand_tufts` lay them
// out, and later frames write the same tufts to the same triangles so the structure is refit in place
// (`GrassCardBuild`).
//
// A refit cannot add triangles, so a layout also holds tufts that may stand before the eye has moved `card_lead` metres
// or a puddle has dried; one that does not stand collapses onto its foot.
//
// `card_tufts` names each triangle's tuft, so the pass runs one thread a triangle: one a tuft waits for the group's
// largest model and takes 13 times as long.

// Group 0 is the ring (`GrassRingParameters`), as the cull binds it. Group 1 (`GrassCardsParameters`) holds the models'
// arenas, the wind and the outputs:
// - three floats a corner;
// - four words a triangle: its model with its texture widths a metre, then each corner's coordinate;
// - `card_cells`: triangles of each window cell, turned into its first triangle by the sum;
// - `card_firsts`: each tuft's first triangle within its cell;
// - `card_tufts`: the window tuft of each triangle;
// - the triangles' draw (`GrassCardDraw`).

// Words of a triangle's corners and of its record.
const CARD_VERTEX_WORDS: u32 = 9u;
const CARD_TRIANGLE_WORDS: u32 = 4u;

// Bits of a quiet NaN, which mark a corner as unwritten.
const NOT_A_NUMBER: u32 = 0x7fc00000u;
// First triangle of a tuft the layout does not hold.
const NOT_LAID_OUT: u32 = 0xffffffffu;

const WORKGROUP: u32 = 64u;
// Threads summing the window's cells, each over a run of them.
const SUM_WORKGROUP: u32 = 256u;

// Ring cell of a window cell and its tuft count, 0 where the cell is not current or is out of the cards' reach.
struct CardCell {
  cell: u32,
  tufts: u32,
}

// Tuft as a card: its place and yaw, its cached record, and its look once shrunk, thinned and flooded. `look.x` is 0
// for a tuft that casts no card.
struct CardTuft {
  place: vec4<f32>,
  kept: vec4<f32>,
  look: vec4<f32>,
}

var<workgroup> sums: array<u32, SUM_WORKGROUP>;

// Returns a tuft's fixed chance, 0 to 1, hashed from its place.
fn card_chance(place: vec3<f32>) -> f32 {
  var bits: u32 = bitcast<u32>(place.x) * 0x9e3779b1u ^ bitcast<u32>(place.z) * 0x85ebca77u;

  bits = (bits ^ (bits >> 15u)) * 0x2c1b3c6du;
  bits = (bits ^ (bits >> 12u)) * 0x297a2d39u;

  return f32(bits >> 8u) / 16777216.0;
}

// Returns the size share of a card `from_eye` metres from the eye: 1 before the fade, 0 past the reach.
fn card_share(from_eye: f32) -> f32 {
  return saturate((params.card_reach - from_eye) / params.card_fade);
}

// Returns the ring cell of window cell `window`, wrapping its slot round the ring's line as `ring_axis` does.
fn window_cell(window: u32) -> u32 {
  let line: i32 = params.reach * 2 + 1;
  let at: vec2<i32> = ((params.center + window_offset(window)) % line + line) % line;

  return u32(at.y * line + at.x);
}

// Returns the offset of `window` from the eye's slot, in slots.
fn window_offset(window: u32) -> vec2<i32> {
  let side: u32 = window_side();

  return vec2<i32>(i32(window % side), i32(window / side)) - params.card_slots;
}

// Returns the window's side in cells: `card_slots` on each side of the eye's.
fn window_side() -> u32 {
  return u32(params.card_slots) * 2u + 1u;
}

// Returns the ring cell of `window`, with no tufts where it is outside the ring, stale or out of the cards' reach.
fn card_cell(window: u32) -> CardCell {
  if (any(abs(window_offset(window)) > vec2<i32>(params.reach))) {
    return CardCell(0u, 0u);
  }

  let cell: u32 = window_cell(window);
  let slot: RingSlot = ring_slot(cell);
  // Distance to a slot's middle within which some of its tufts may stand: one slot past the reach.
  let slot_reach: f32 = min(params.fade, params.card_reach + GRASS_SLOT_METERS) + params.card_lead;

  if (!is_current(cell, slot) || ring_cell(cell, slot).distance > slot_reach * slot_reach) {
    return CardCell(cell, 0u);
  }

  return CardCell(cell, min(keys[cell * GRASS_KEY_WORDS + 3u], params.per_cell));
}

// Returns the distance from the eye to `place`, in metres.
fn card_distance(place: vec3<f32>) -> f32 {
  return distance(place, vec3<f32>(params.eye.x, params.eye.y, -params.eye.z));
}

// Returns whether the layout holds the ring cell's `tuft`.
//
// A layout kept over frames (`card_lead` above 0) goes by distance alone, since the slot's distance and the weather may
// change under it.
fn is_laid_out(cell: u32, tuft: u32) -> bool {
  if (params.card_lead <= 0.0) {
    return card_tuft(cell, tuft).look.x > 0.0;
  }

  let place: vec3<f32> = cached[(cell * params.per_cell + tuft) * 2u].xyz;
  let from_eye: f32 = max(card_distance(place) - params.card_lead, 0.0);

  return card_share(from_eye) > 0.0
    && card_thinned(card_kept(from_eye, params.card_thin_from), card_chance(place)) > 0.0;
}

// Returns the ring cell's `tuft` as a card this frame.
fn card_tuft(cell: u32, tuft: u32) -> CardTuft {
  let source: u32 = (cell * params.per_cell + tuft) * 2u;
  let place: vec4<f32> = cached[source];
  let kept: vec4<f32> = cached[source + 1u];
  let kept_look: vec4<f32> = ring_tuft_look(ring_cell(cell, ring_slot(cell)), kept);
  let from_eye: f32 = card_distance(place.xyz);
  let shrink: f32 = card_share(from_eye);
  let thinned: f32 = card_thinned(card_kept(from_eye, params.card_thin_from), card_chance(place.xyz));
  let unflooded: f32 = puddle_kept(place.xyz, from_eye);
  let share: f32 = select(shrink * thinned * unflooded, 0.0, shrink <= 0.0 || thinned <= 0.0 || unflooded <= 0.0);

  return CardTuft(place, kept, vec4<f32>(max(kept_look.x, 0.0) * share, kept_look.yzw));
}

// Counts each window cell's triangles and each tuft's first within the cell, one thread a window cell.
@compute @workgroup_size(64)
fn cs_count_cards(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
  let window: u32 = compute_index(id, groups, WORKGROUP);

  if (window >= arrayLength(&card_cells)) {
    return;
  }

  let cell: CardCell = card_cell(window);
  var total: u32 = 0u;

  for (var tuft: u32 = 0u; tuft < params.per_cell; tuft++) {
    var first: u32 = NOT_LAID_OUT;

    if (tuft < cell.tufts && is_laid_out(cell.cell, tuft)) {
      first = total;
      total += models[u32(cached[(cell.cell * params.per_cell + tuft) * 2u + 1u].y)].index_count / 3u;
    }

    card_firsts[window * params.per_cell + tuft] = first;
  }

  card_cells[window] = total;
}

// Turns the window cells' counts into their first triangles and writes the draw, in one workgroup with a run of cells a
// thread.
@compute @workgroup_size(256)
fn cs_sum_cards(@builtin(local_invocation_index) thread: u32) {
  let cells: u32 = arrayLength(&card_cells);
  let run: u32 = (cells + SUM_WORKGROUP - 1u) / SUM_WORKGROUP;
  let first: u32 = min(thread * run, cells);
  let last: u32 = min(first + run, cells);
  var own: u32 = 0u;

  for (var window: u32 = first; window < last; window++) {
    own += card_cells[window];
  }

  sums[thread] = own;
  workgroupBarrier();

  // Inclusive scan of the runs' sums, doubling its stride.
  for (var stride: u32 = 1u; stride < SUM_WORKGROUP; stride *= 2u) {
    let before: u32 = select(0u, sums[thread - min(stride, thread)], thread >= stride);

    workgroupBarrier();
    sums[thread] += before;
    workgroupBarrier();
  }

  var at: u32 = sums[thread] - own;

  for (var window: u32 = first; window < last; window++) {
    let count: u32 = card_cells[window];

    card_cells[window] = at;
    at += count;
  }

  // The cascades' draw, clamped to the triangles the buffers hold; `asked` keeps the unclamped count.
  if (thread == SUM_WORKGROUP - 1u) {
    let asked: u32 = sums[thread];

    card_draw.vertex_count = min(asked, arrayLength(&card_tufts)) * 3u;
    card_draw.instance_count = 1u;
    card_draw.first_vertex = 0u;
    card_draw.first_instance = 0u;
    card_draw.asked = asked;
  }
}

// Marks every triangle as unwritten before the layout fills them.
@compute @workgroup_size(64)
fn cs_clear_cards(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
  let triangle: u32 = compute_index(id, groups, WORKGROUP);

  if (triangle >= arrayLength(&card_triangles) / CARD_TRIANGLE_WORDS) {
    return;
  }

  for (var corner: u32 = 0u; corner < 3u; corner++) {
    card_vertices[triangle * CARD_VERTEX_WORDS + corner * 3u] = NOT_A_NUMBER;
  }
}

// Returns the number of triangles laid out, at most what the buffers hold.
fn count_laid_out() -> u32 {
  return card_draw.vertex_count / 3u;
}

// Writes each laid out tuft's index to its triangles, one thread a tuft of each window cell.
@compute @workgroup_size(64)
fn cs_expand_tufts(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
  let index: u32 = compute_index(id, groups, WORKGROUP);

  if (index >= arrayLength(&card_firsts) || card_firsts[index] == NOT_LAID_OUT) {
    return;
  }

  let window: u32 = index / params.per_cell;
  let model: u32 = u32(cached[(window_cell(window) * params.per_cell + index % params.per_cell) * 2u + 1u].y);
  let first: u32 = card_cells[window] + card_firsts[index];
  let last: u32 = min(first + models[model].index_count / 3u, count_laid_out());

  for (var triangle: u32 = first; triangle < last; triangle++) {
    card_tufts[triangle] = index;
  }
}

// Writes one corner's position.
fn write_corner(triangle: u32, corner: u32, position: vec3<f32>) {
  let base: u32 = triangle * CARD_VERTEX_WORDS + corner * 3u;

  card_vertices[base] = bitcast<u32>(position.x);
  card_vertices[base + 1u] = bitcast<u32>(position.y);
  card_vertices[base + 2u] = bitcast<u32>(position.z);
}

// Writes one card as its tuft stands this frame, one thread a triangle.
@compute @workgroup_size(64)
fn cs_grass_cards(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
  let at: u32 = compute_index(id, groups, WORKGROUP);

  if (at >= count_laid_out()) {
    return;
  }

  let index: u32 = card_tufts[at];
  let window: u32 = index / params.per_cell;
  let card: CardTuft = card_tuft(window_cell(window), index % params.per_cell);

  if (card.look.x <= 0.0) {
    for (var corner: u32 = 0u; corner < 3u; corner++) {
      write_corner(at, corner, card.place.xyz);
    }

    return;
  }

  let place: vec4<f32> = card.place;
  let model_index: u32 = u32(card.kept.y);
  let model: GrassModel = models[model_index];
  let first_corner: u32 = model.first_index + (at - card_cells[window] - card_firsts[index]) * 3u;
  let stance: TuftStance = tuft_stance(wind, card.look);
  var corners: array<vec3<f32>, 3>;
  var coordinates: array<vec2<f32>, 3>;

  for (var corner: u32 = 0u; corner < 3u; corner++) {
    let vertex: u32 = indices[first_corner + corner];
    let position: vec3<f32> =
      vec3<f32>(positions[vertex * 3u], positions[vertex * 3u + 1u], positions[vertex * 3u + 2u]);
    let standing: vec3<f32> = tuft_standing(place, card.look.x, stance, position);
    let share: f32 = position.y / max(model.shape.w, 0.0001);

    var bent: vec3<f32> = tuft_swayed(wind, standing, place.y, stance.waving, share, false);

    for (var slot: u32 = 0u; slot < u32(wind.bending.w); slot++) {
      bent = tuft_bent(bent, standing.y - place.y, wind.bending, wind.benders[slot * 2u], wind.benders[slot * 2u + 1u]);
    }

    corners[corner] = bent;
    coordinates[corner] = vec2<f32>(uvs[vertex * 2u], uvs[vertex * 2u + 1u]);
  }

  let world_area: f32 = length(cross(corners[1] - corners[0], corners[2] - corners[0]));
  let uv_step: vec2<f32> = coordinates[1] - coordinates[0];
  let uv_turn: vec2<f32> = coordinates[2] - coordinates[0];
  let uv_area: f32 = abs(uv_step.x * uv_turn.y - uv_step.y * uv_turn.x);
  let density: f32 = sqrt(uv_area / max(world_area, 1e-8));

  for (var corner: u32 = 0u; corner < 3u; corner++) {
    write_corner(at, corner, corners[corner]);
    card_triangles[at * CARD_TRIANGLE_WORDS + 1u + corner] = pack2x16float(coordinates[corner]);
  }

  card_triangles[at * CARD_TRIANGLE_WORDS] = model_index | (pack2x16float(vec2<f32>(density, 0.0)) << 16u);
}
