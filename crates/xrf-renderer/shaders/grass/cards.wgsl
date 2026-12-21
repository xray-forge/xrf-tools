#import "common/compute_grid"
#import "grass/card_thinning"
#import "grass/puddles"
#import "grass/ring"
#import "grass/tuft"
#import "generated/grass/cards"

// The grass's cards, which cast its shadows: every tuft the ring holds within `card_reach` metres of the eye, kept as
// the cull keeps it but whether the view sees it or not, its model's triangles stood, swayed and bent where the grass
// draw stands them this frame, so the shadows meet the grass the frame draws, cut out by its texture's alpha: an
// acceleration structure is built over them where the view traces its light (`GrassCards`), and
// `grass/card_shadow.wgsl` draws them into the sun's nearest cascades where those shadow the frame. Over the reach's
// last `card_fade` metres each tuft shrinks to its foot, so its shadow fades out smoothly as the eye moves rather than
// popping at the reach; past it the grass casts no shadow. A triangle the frame leaves unwritten has every corner's `x`
// not a number, which the build and the draw take as no triangle.
//
// The tufts' triangles stand in a fixed order, the window's cells in turn and each cell's tufts in turn, laid out by
// `cs_count_cards` to `cs_expand_tufts` and kept by the frames after, which write the same tufts to the same triangles
// so the structure is refit in place (`GrassCardBuild`). A layout holds every tuft that stands or may before the eye
// has moved `card_lead` metres, or a puddle has dried, as a refit can add none: one laid out and not standing collapses
// onto its foot. A layout names the tuft each triangle stands for (`card_tufts`), so a frame stands a triangle a
// thread: a thread a tuft left each group waiting for its largest model, 0.54 ms against 0.04 on a shipped set of 2 to
// 73 triangles.

// It binds the ring at group 0 (`GrassRingParameters`), as the cull does, and at group 1 the models' arenas, the wind
// and what is written (`GrassCardsParameters`): three floats a corner, then four words a triangle (its model and how
// many of its texture's widths a metre of it spans, then each corner's coordinate), the triangles each window cell's
// tufts take and then the first of them, each tuft's first within its cell, the window's tuft each triangle stands
// for, and their draw (`GrassCardDraw`).

// Words a triangle's corners and record take.
const CARD_VERTEX_WORDS: u32 = 9u;
const CARD_TRIANGLE_WORDS: u32 = 4u;

// A quiet not-a-number's bits, which mark a corner as none.
const NOT_A_NUMBER: u32 = 0x7fc00000u;
// A tuft's first triangle where the layout holds none for it.
const NOT_LAID_OUT: u32 = 0xffffffffu;

const WORKGROUP: u32 = 64u;
// Threads summing the window's cells, each over a run of them.
const SUM_WORKGROUP: u32 = 256u;

// The ring's cell a window cell stands for and the tufts laid out for it, none where it stands for no current cell the
// cards may reach.
struct CardCell {
  cell: u32,
  tufts: u32,
}

// A tuft as the cards stand it: where it is, what the cull kept of it, and how it looks once shrunk, thinned and
// flooded; `look.x` nought for one that stands no card.
struct CardTuft {
  place: vec4<f32>,
  kept: vec4<f32>,
  look: vec4<f32>,
}

var<workgroup> sums: array<u32, SUM_WORKGROUP>;

// A tuft's own chance, from nothing to one, by where it stands, alike every frame.
fn card_chance(place: vec3<f32>) -> f32 {
  var bits: u32 = bitcast<u32>(place.x) * 0x9e3779b1u ^ bitcast<u32>(place.z) * 0x85ebca77u;

  bits = (bits ^ (bits >> 15u)) * 0x2c1b3c6du;
  bits = (bits ^ (bits >> 12u)) * 0x297a2d39u;

  return f32(bits >> 8u) / 16777216.0;
}

// The share of its size a tuft stands as a card at `from_eye` metres from the eye: whole short of the fade, nothing
// past the reach.
fn card_share(from_eye: f32) -> f32 {
  return saturate((params.card_reach - from_eye) / params.card_fade);
}

// The ring's cell holding the slot of `window`, counted across the window from its corner: `ring_axis` holds a slot in
// the cell its place is, taken round the ring's line.
fn window_cell(window: u32) -> u32 {
  let line: i32 = params.reach * 2 + 1;
  let at: vec2<i32> = ((params.center + window_offset(window)) % line + line) % line;

  return u32(at.y * line + at.x);
}

// Slots `window` stands from the eye's on each axis.
fn window_offset(window: u32) -> vec2<i32> {
  let side: u32 = window_side();

  return vec2<i32>(i32(window % side), i32(window / side)) - params.card_slots;
}

// Cells the window spans each way, `card_slots` about the eye's.
fn window_side() -> u32 {
  return u32(params.card_slots) * 2u + 1u;
}

// What `window` stands for: no tufts where it is past the ring, stale, or further than the cards may reach.
fn card_cell(window: u32) -> CardCell {
  if (any(abs(window_offset(window)) > vec2<i32>(params.reach))) {
    return CardCell(0u, 0u);
  }

  let cell: u32 = window_cell(window);
  let slot: RingSlot = ring_slot(cell);
  // A slot's middle within which some of its tufts may stand: a slot's width past the reach.
  let slot_reach: f32 = min(params.fade, params.card_reach + GRASS_SLOT_METERS) + params.card_lead;

  if (!is_current(cell, slot) || ring_cell(cell, slot).distance > slot_reach * slot_reach) {
    return CardCell(cell, 0u);
  }

  return CardCell(cell, min(keys[cell * GRASS_KEY_WORDS + 3u], params.per_cell));
}

// Metres from the eye to a tuft at `place`.
fn card_distance(place: vec3<f32>) -> f32 {
  return distance(place, vec3<f32>(params.eye.x, params.eye.y, -params.eye.z));
}

// Whether the layout holds the ring cell's `tuft`: it stands now, or, in a layout kept, may while the layout is, by its
// distance alone. What the eye's place within its slot or the weather decides besides may change under a kept layout.
fn is_laid_out(cell: u32, tuft: u32) -> bool {
  if (params.card_lead <= 0.0) {
    return card_tuft(cell, tuft).look.x > 0.0;
  }

  let place: vec3<f32> = cached[(cell * params.per_cell + tuft) * 2u].xyz;
  let from_eye: f32 = max(card_distance(place) - params.card_lead, 0.0);

  return card_share(from_eye) > 0.0
    && card_thinned(card_kept(from_eye, params.card_thin_from), card_chance(place)) > 0.0;
}

// The ring cell's `tuft` as a card this frame.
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

// Each window cell's triangles counted, and each of its tufts' first within it: an invocation a window cell.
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

// The window cells' counts turned into each one's first triangle, and their total kept: one workgroup, each thread
// over a run of cells.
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

  // An inclusive scan of the runs' sums, doubling its stride.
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

  // The cascades' draw of the triangles laid out, as many as the cards hold at most, and how many were asked for.
  if (thread == SUM_WORKGROUP - 1u) {
    let asked: u32 = sums[thread];

    card_draw.vertex_count = min(asked, arrayLength(&card_tufts)) * 3u;
    card_draw.instance_count = 1u;
    card_draw.first_vertex = 0u;
    card_draw.first_instance = 0u;
    card_draw.asked = asked;
  }
}

// Every triangle marked as none before the tufts laid out take theirs.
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

// The triangles laid out, as many as the cards hold at most.
fn count_laid_out() -> u32 {
  return card_draw.vertex_count / 3u;
}

// The tufts laid out expanded into their triangles, each named its tuft: an invocation a tuft of each window cell.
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

// One corner written.
fn write_corner(triangle: u32, corner: u32, position: vec3<f32>) {
  let base: u32 = triangle * CARD_VERTEX_WORDS + corner * 3u;

  card_vertices[base] = bitcast<u32>(position.x);
  card_vertices[base + 1u] = bitcast<u32>(position.y);
  card_vertices[base + 2u] = bitcast<u32>(position.z);
}

// One card, stood as its tuft stands this frame: an invocation a triangle.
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

    corners[corner] = tuft_bent(wind, tuft_swayed(wind, standing, place.y, stance.waving, share, false),
      standing.y - place.y, false);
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
