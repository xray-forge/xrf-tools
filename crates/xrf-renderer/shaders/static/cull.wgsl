#import "common/compute_grid"
#import "common/camera"
#import "common/pyramid_occlusion"
#import "static/records"
#import "generated/static/cull"

// Decides which clusters a frame draws. Each visible cluster is appended to its batch's run of the list, which the
// batch's indirect draw reads as instances, and to the run of every surface pass its surface takes part in.
//
// Occlusion is culled in two phases. The early phase tests clusters against last frame's depth pyramid through last
// frame's view, and sets the hidden ones aside as candidates. Once the kept clusters are drawn and this frame's pyramid
// is built from their depth, the late phase tests the candidates again and appends the visible ones after the early
// ones, for a second draw.

// Flags of a shadow view (`ShadowCull`'s constants), which narrow what its frustum holds. Every shadow view casts trees
// whatever their impostor says, picks bands and discards by the camera's distance, and is never occluded.
//
// Sun cascade view that keeps only the trees whose shadows can fall in the camera's view (`params.receivers`). It suits
// trees redrawn often enough to follow the camera, never a layer kept over several frames.
const VIEW_RECEIVED: u32 = 1u;
// Light's face, kept while its casters do not change. Trees cast at their finest band and nothing small is dropped, so
// the map does not depend on the camera.
const VIEW_FINEST: u32 = 2u;
// Top-down map of the level's water, which keeps only water.
const VIEW_WATER: u32 = 4u;
// Movable rows only, drawn every frame over a kept cascade. Every other shadow view leaves them out, since a kept view
// is not told of transform updates.
const VIEW_MOVABLE: u32 = 8u;

// `EPS_S`: smallest range a fade is divided by.
const RANGE_EPSILON: f32 = 1e-6;
// Most workgroups in one row of the late phase's dispatch, the limit of one dimension.
const LATE_ROW: u32 = 65535u;

// Start of the current view's range in the visible list and in the draw arguments: 0 for the camera,
// `shadow_views.ranges` for a shadow view, whose owner's views share the buffers.
var<private> list_base: u32 = 0u;
var<private> args_base: u32 = 0u;

// Returns whether a sphere lies wholly outside an inward plane.
fn is_outside(sphere: vec4<f32>, p: vec4<f32>) -> bool {
  return dot(p.xyz, sphere.xyz) + p.w < -sphere.w;
}

fn is_in_frustum(sphere: vec4<f32>) -> bool {
  if (sphere.w < 0.0) {
    return false;
  }

  for (var plane: u32 = 0u; plane < 6u; plane++) {
    if (is_outside(sphere, camera.planes[plane])) {
      return false;
    }
  }

  return true;
}

// Returns whether a sphere touches a shadow view's frustum (`shadow_views`).
fn is_in_view(sphere: vec4<f32>, view: u32) -> bool {
  if (sphere.w < 0.0) {
    return false;
  }

  for (var plane: u32 = 0u; plane < 6u; plane++) {
    if (is_outside(sphere, shadow_views.planes[view * 6u + plane])) {
      return false;
    }
  }

  return true;
}

// Returns whether a sun cascade's caster can shade something the camera sees.
//
// Its sphere, swept along the light to the cascade's `far` plane, is tested against the camera's frustum, widened for a
// turn (`params.receivers`).
fn casts_into_view(sphere: vec4<f32>, far: vec4<f32>) -> bool {
  let end: vec3<f32> = sphere.xyz - far.xyz * max(dot(far.xyz, sphere.xyz) + far.w, 0.0);

  for (var plane: u32 = 0u; plane < 6u; plane++) {
    let p: vec4<f32> = params.receivers[plane];

    if (max(dot(p.xyz, sphere.xyz), dot(p.xyz, end)) + p.w < -sphere.w) {
      return false;
    }
  }

  return true;
}

// Returns whether a `VIEW_RECEIVED` view with far plane `far` drops a caster at `sphere`. Only trees are dropped.
fn is_tree_unreceived(slot: Slot, sphere: vec4<f32>, far: vec4<f32>) -> bool {
  return slot.vertex_layout == TREE_LAYOUT && !casts_into_view(sphere, far);
}

// Returns a sphere's share of the screen as the engine weighs it, `r / d²`. An orthographic view gets a value above
// every threshold, so it draws everything at its finest.
fn screen_area(sphere: vec4<f32>) -> f32 {
  if (params.lod_origin.w == 0.0) {
    return 3.0e38;
  }

  let offset: vec3<f32> = sphere.xyz - params.lod_origin.xyz;

  return sphere.w / (dot(offset, offset) + 1e-7);
}

// Returns the number of draw lists: one a batch, then one for each pair of layout and surface pass.
fn list_count() -> u32 {
  return params.batch_count + LAYOUT_COUNT * SURFACE_PASS_COUNT;
}

// Returns the draw list of a layout's surfaces in a surface pass.
fn pass_list(vertex_layout: u32, surface_pass: u32) -> u32 {
  return params.batch_count + vertex_layout * SURFACE_PASS_COUNT + surface_pass;
}

// Returns the index of a word after the draw lists' arguments. Words 0 to 3 count clusters and triangles drawn, then
// occluded, for the readouts. The impostors' draw arguments follow, with their instance count in word 5.
fn stats_at(word: u32) -> u32 {
  return list_count() * 4u + word;
}

// Returns the index of a word after the late arguments in the late buffer: three of the dispatch, then the candidate
// count.
fn late_at(word: u32) -> u32 {
  return list_count() * 4u + word;
}

// Writes a cluster into a draw list's run. Only a batch's list counts it for the readouts, so it is counted once.
fn put(list: u32, index: u32, cluster: u32, place: u32) {
  let region: Region = regions[list];

  if (index < region.capacity) {
    lists[list_base + region.base + index] = vec2<u32>(cluster, place);

    if (list < params.batch_count) {
      atomicAdd(&args[args_base + stats_at(0u)], 1u);
      atomicAdd(&args[args_base + stats_at(1u)], clusters[cluster].triangles);
    }
  }
}

// Appends a cluster to a draw list's run; the late phase appends after the early clusters.
fn append(list: u32, cluster: u32, place: u32, is_late: bool) {
  let count: u32 = args_base + list * 4u + 1u;

  if (is_late) {
    put(list, atomicLoad(&args[count]) + atomicAdd(&late[list * 4u + 1u], 1u), cluster, place);
  } else {
    put(list, atomicAdd(&args[count], 1u), cluster, place);
  }
}

// Appends a cluster to its batch's list and to the list of each surface pass its slot takes part in.
fn append_drawn(slot: Slot, cluster: u32, place: u32, is_late: bool) {
  append(slot.batch, cluster, place, is_late);

  for (var surface_pass: u32 = 0u; surface_pass < SURFACE_PASS_COUNT; surface_pass++) {
    if ((slot.passes & (1u << surface_pass)) != 0u) {
      append(pass_list(slot.vertex_layout, surface_pass), cluster, place, is_late);
    }
  }
}

fn set_aside(cluster: u32, place: u32) {
  let index: u32 = atomicAdd(&late[late_at(3u)], 1u);

  if (index < params.candidate_capacity) {
    candidates[index] = vec2<u32>(cluster, place);
  }
}

// Returns whether a sphere lies wholly behind the pyramid's depth, seen through a view.
fn is_occluded(sphere: vec4<f32>, view: mat4x4<f32>, projection: mat4x4<f32>) -> bool {
  return is_sphere_occluded(pyramid, occlusion.size, occlusion.levels, sphere, view, projection);
}

// Returns whether last frame's depth hides a cluster, so the early phase sets it aside.
fn is_hidden_early(sphere: vec4<f32>) -> bool {
  return params.is_occluding != 0u && occlusion.has_history != 0u &&
    is_occluded(sphere, occlusion.view, occlusion.projection);
}

// Appends a cluster in the frustum, or sets it aside for the late phase where last frame's depth hid it.
fn keep(slot: Slot, cluster: u32, place: u32, sphere: vec4<f32>) {
  if (is_hidden_early(sphere)) {
    set_aside(cluster, place);
  } else {
    append_drawn(slot, cluster, place, false);
  }
}

// Returns a cluster's sphere moved by its place's matrix and grown by the largest scale.
fn placed_sphere(sphere: vec4<f32>, place: Place) -> vec4<f32> {
  let center: vec4<f32> = place.transform * vec4<f32>(sphere.xyz, 1.0);

  return vec4<f32>(center.xyz, sphere.w * place.info.w);
}

@compute @workgroup_size(64)
fn cs_cull_singles(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
  let index: u32 = compute_index(id, groups, 64u);

  if (index >= params.cluster_count) {
    return;
  }

  let cluster: Cluster = clusters[index];
  let slot: Slot = slots[cluster.slot];

  if (cluster.triangles == 0u || slot.kind != SLOT_SINGLE) {
    return;
  }

  let sphere: vec4<f32> = placed_sphere(spheres[index], places[slot.place]);

  if (is_in_frustum(sphere)) {
    keep(slot, index, slot.place, sphere);
  }
}

// Picks trees, impostor or both for each clump, one thread an impostor, as `add_leafs_static`'s `MT_LOD` case does.
//
// A clump's screen area, times its `lod_factor`, is compared with the engine's thresholds: above `r_ssaLOD_B` the trees
// draw, below `r_ssaLOD_A` the impostor does, between them both do, and below `r_ssaDISCARD` neither. For an impostor
// it writes the two facets facing the camera best, their blend and the fade, as `render_lods` does.
@compute @workgroup_size(64)
fn cs_cull_impostors(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
  let index: u32 = compute_index(id, groups, 64u);

  if (index >= params.impostor_count) {
    return;
  }

  let impostor: Impostor = impostors[index];
  let sphere: vec4<f32> = impostor.sphere;
  // An impostor without a sphere is never drawn, so its clump always draws its trees.
  var state: u32 = select(LOD_TREES, 0u, sphere.w > 0.0);
  var best: u32 = 0u;
  var next: u32 = 0u;
  var bytes: u32 = 0u;

  if (sphere.w > 0.0) {
    let area: f32 = screen_area(sphere) * impostor.factor;

    if (params.is_impostors == 0u || area > params.lod_b) {
      state |= LOD_TREES;
    }

    if (params.is_impostors != 0u && area < params.lod_a && area >= params.discard_below) {
      let direction: vec3<f32> = normalize(sphere.xyz - camera.position.xyz);
      var first: f32 = -2.0;
      var second: f32 = -2.0;
      var third: f32 = -2.0;

      state |= LOD_IMPOSTOR;

      for (var facet: u32 = 0u; facet < IMPOSTOR_FACETS; facet++) {
        let facing: f32 = dot(direction, impostor.normals[facet].xyz);

        if (facing > first) {
          third = second;
          second = first;
          next = best;
          first = facing;
          best = facet;
        } else if (facing > second) {
          third = second;
          second = facing;
          next = facet;
        } else if (facing > third) {
          third = facing;
        }
      }

      let fade: f32 = 1.0 - (area - params.lod_b) / max(params.lod_a - params.lod_b, RANGE_EPSILON);
      let blend: f32 = 0.5 + 0.5 * (1.0 - (second - third) / max(first - third, RANGE_EPSILON));

      bytes = u32(clamp(floor(fade * 255.0), 0.0, 255.0)) | (u32(clamp(floor(blend * 255.5), 0.0, 255.0)) << 8u);
    }
  }

  terms[index] = vec4<u32>(best, next, bytes, state);

  if ((state & LOD_IMPOSTOR) != 0u && is_in_frustum(sphere)) {
    impostor_list[atomicAdd(&args[stats_at(5u)], 1u)] = index;
  }
}

// Returns whether a progressive mesh's band is the one its distance picks. Slide windows are spread evenly over the
// bands.
fn is_band_drawn(band_word: u32, area: f32) -> bool {
  let band: u32 = row_band(band_word);
  let bands: u32 = row_bands(band_word);
  let windows: u32 = row_windows(band_word);
  let detail: f32 = sqrt(clamp((area - params.glod_end) / (params.glod_start - params.glod_end), 0.0, 1.0));
  let window: u32 = u32(floor((1.0 - detail) * f32(max(windows, 1u) - 1u) + 0.5));

  return window * bands / max(windows, 1u) == band;
}

// Returns whether a row's band is drawn at screen share `area`; one at or below `r_ssaDISCARD` is dropped.
fn is_row_shown(band_word: u32, area: f32) -> bool {
  return area > params.discard_below && is_band_drawn(band_word, area);
}

@compute @workgroup_size(64)
fn cs_cull_rows(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
  let index: u32 = compute_index(id, groups, 64u);

  if (index >= params.row_count) {
    return;
  }

  let row: Row = rows[index];

  // A first-person place is in the eye's space and in front of everything, so it draws whole, neither frustum culled
  // nor occluded, as X-Ray draws hud models.
  if (is_row_first_person(row.band)) {
    let slot: Slot = slots[row.slot];

    for (var offset: u32 = 0u; offset < slot.cluster_count; offset++) {
      let cluster: u32 = slot.first_cluster + offset;

      if (clusters[cluster].triangles != 0u) {
        append_drawn(slot, cluster, row.place, false);
      }
    }

    return;
  }

  // A tree with an impostor is drawn only while its clump is near enough; shadow views always cast it.
  if (row.lod != NO_LOD && (terms[row.lod].w & LOD_TREES) == 0u) {
    return;
  }

  if (!is_row_shown(row.band, screen_area(row.sphere)) || !is_in_frustum(row.sphere)) {
    return;
  }

  let slot: Slot = slots[row.slot];
  let place: Place = places[row.place];

  for (var offset: u32 = 0u; offset < slot.cluster_count; offset++) {
    let cluster: u32 = slot.first_cluster + offset;
    let sphere: vec4<f32> = placed_sphere(spheres[cluster], place);

    // A cluster without a whole triangle is skipped, since the vertex pull would compute its last index below 0.
    if (clusters[cluster].triangles != 0u && is_in_frustum(sphere)) {
      keep(slot, cluster, row.place, sphere);
    }
  }
}

// Clamps each draw list's instance count to its run, so an overflow draws what fits and never reads the next list's
// run. It also starts each late draw where the early one ends, and sizes the late phase by the candidates.
@compute @workgroup_size(64)
fn cs_clamp_counts(@builtin(global_invocation_id) id: vec3<u32>) {
  let list: u32 = id.x;

  if (list == 0u) {
    let candidates: u32 = min(atomicLoad(&late[late_at(3u)]), params.candidate_capacity);
    let groups: u32 = (candidates + 63u) / 64u;

    // Laid in rows one dimension can hold, as `compute_index` reads them back.
    atomicStore(&late[late_at(0u)], min(groups, LATE_ROW));
    atomicStore(&late[late_at(1u)], (groups + LATE_ROW - 1u) / LATE_ROW);
    atomicStore(&late[late_at(3u)], candidates);
  }

  if (list >= list_count()) {
    return;
  }

  let region: Region = regions[list];
  let count: u32 = min(atomicLoad(&args[list * 4u + 1u]), region.capacity);

  atomicStore(&args[list * 4u + 1u], count);
  atomicStore(&late[list * 4u + 3u], region.base + count);
}

// All shadow views of one owner are culled in one dispatch a phase (`shadow_views`): a cluster is read once, tested
// against each view's frustum and flags, and appended to the lists of the views that keep it. No camera is bound; the
// camera's distance comes from `params`.

fn has_flag(view: u32, flag: u32) -> bool {
  return (shadow_views.ranges[view].z & flag) != 0u;
}

// Selects a view's range of the shared visible list and draw arguments for appending.
fn use_view(view: u32) {
  list_base = shadow_views.ranges[view].x;
  args_base = shadow_views.ranges[view].y;
}

// Returns whether a view takes a slot's casters at all. Water, translucent surfaces and wall marks cast no shadow, and
// a `VIEW_WATER` view takes only water.
fn casts_into(slot: Slot, view: u32) -> bool {
  let is_water: bool = slot.batch >= DEFERRED_BATCH_COUNT && slot.batch < WATER_BATCH_END;

  return select(slot.batch < DEFERRED_BATCH_COUNT, is_water, has_flag(view, VIEW_WATER));
}

// Returns whether a view keeps a slot's caster at `sphere`: one it takes, in its frustum, and for a `VIEW_RECEIVED`
// view, not a tree whose shadow falls out of sight.
fn is_kept_by(slot: Slot, sphere: vec4<f32>, view: u32) -> bool {
  let far: vec4<f32> = shadow_views.planes[view * 6u + 4u];

  return casts_into(slot, view) && is_in_view(sphere, view) &&
    !(has_flag(view, VIEW_RECEIVED) && is_tree_unreceived(slot, sphere, far));
}

// Returns whether a view takes a row by its mobility: `VIEW_MOVABLE` takes only movable rows, every other view only the
// rest.
//
// The two cases are spelt out because `is_movable == has_flag(..)` keeps static rows as movable on the GPU.
fn takes_mobility(is_movable: bool, view: u32) -> bool {
  if (has_flag(view, VIEW_MOVABLE)) {
    return is_movable;
  }

  return !is_movable;
}

// Culls single draws for every view. They stand at a sector's static place, so a `VIEW_MOVABLE` view takes none.
@compute @workgroup_size(64)
fn cs_cull_shadow_singles(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
  let index: u32 = compute_index(id, groups, 64u);

  if (index >= params.cluster_count) {
    return;
  }

  let cluster: Cluster = clusters[index];
  let slot: Slot = slots[cluster.slot];

  if (cluster.triangles == 0u || slot.kind != SLOT_SINGLE) {
    return;
  }

  let sphere: vec4<f32> = placed_sphere(spheres[index], places[slot.place]);

  for (var view: u32 = 0u; view < shadow_views.count.x; view++) {
    if (!has_flag(view, VIEW_MOVABLE) && is_kept_by(slot, sphere, view)) {
      use_view(view);
      append_drawn(slot, index, slot.place, false);
    }
  }
}

// Culls rows for every view, as `cs_cull_rows` does for the camera: the row is tested against each view, then its
// clusters against the frustum of each view that kept it.
@compute @workgroup_size(64)
fn cs_cull_shadow_rows(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
  let index: u32 = compute_index(id, groups, 64u);

  if (index >= params.row_count) {
    return;
  }

  let row: Row = rows[index];

  // A first-person place is in the eye's space and casts no shadow.
  if (is_row_first_person(row.band)) {
    return;
  }

  let is_movable: bool = is_row_movable(row.band);
  let is_shown: bool = is_row_shown(row.band, screen_area(row.sphere));
  let is_finest: bool = row_band(row.band) == 0u;
  let slot: Slot = slots[row.slot];
  var seen: u32 = 0u;

  for (var view: u32 = 0u; view < shadow_views.count.x; view++) {
    let is_drawn: bool = select(is_shown, is_finest, has_flag(view, VIEW_FINEST));

    if (takes_mobility(is_movable, view) && is_drawn && is_kept_by(slot, row.sphere, view)) {
      seen |= 1u << view;
    }
  }

  if (seen == 0u) {
    return;
  }

  let place: Place = places[row.place];

  for (var offset: u32 = 0u; offset < slot.cluster_count; offset++) {
    let cluster: u32 = slot.first_cluster + offset;

    if (clusters[cluster].triangles == 0u) {
      continue;
    }

    let sphere: vec4<f32> = placed_sphere(spheres[cluster], place);

    for (var view: u32 = 0u; view < shadow_views.count.x; view++) {
      if ((seen & (1u << view)) != 0u && is_in_view(sphere, view)) {
        use_view(view);
        append_drawn(slot, cluster, row.place, false);
      }
    }
  }
}

// Clamps each view's draw list counts to their runs, as `cs_clamp_counts` does.
@compute @workgroup_size(64)
fn cs_clamp_shadows(@builtin(global_invocation_id) id: vec3<u32>) {
  let list: u32 = id.x;

  if (list >= list_count()) {
    return;
  }

  let capacity: u32 = regions[list].capacity;

  for (var view: u32 = 0u; view < shadow_views.count.x; view++) {
    let count: u32 = shadow_views.ranges[view].y + list * 4u + 1u;

    atomicStore(&args[count], min(atomicLoad(&args[count]), capacity));
  }
}

// Tests each candidate again against this frame's pyramid through this frame's view.
@compute @workgroup_size(64)
fn cs_cull_late(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
  let index: u32 = compute_index(id, groups, 64u);

  if (index >= atomicLoad(&late[late_at(3u)])) {
    return;
  }

  let candidate: vec2<u32> = candidates[index];
  let cluster: u32 = candidate.x;
  let slot: Slot = slots[clusters[cluster].slot];
  let sphere: vec4<f32> = placed_sphere(spheres[cluster], places[candidate.y]);

  if (is_occluded(sphere, camera.view, camera.projection)) {
    atomicAdd(&args[stats_at(2u)], 1u);
    atomicAdd(&args[stats_at(3u)], clusters[cluster].triangles);
  } else {
    append_drawn(slot, cluster, candidate.y, true);
  }
}

// Clamps each draw list's late count to the space its run has left after the early draw.
@compute @workgroup_size(64)
fn cs_clamp_late(@builtin(global_invocation_id) id: vec3<u32>) {
  let list: u32 = id.x;

  if (list >= list_count()) {
    return;
  }

  let early: u32 = atomicLoad(&args[list * 4u + 1u]);
  let count: u32 = atomicLoad(&late[list * 4u + 1u]);

  atomicStore(&late[list * 4u + 1u], min(count, regions[list].capacity - min(early, regions[list].capacity)));
}
