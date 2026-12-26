#import "common/screen_plane"
#import "frame/light_selection"
#import "generated/frame/light_shadowing"
#import "generated/frame/light_tiles"
#import "frame/light_tiles"

// Visible share of each shadowed light at a pixel, computed before the lights pass: the shadow from the atlas, filtered
// as by `shadow_hw` or `shadow_pcss`, and for the strongest few the contact shadow that `frame/light_contact` marched
// at half size, upsampled here by depth. Each light writes to its slot from `frame/light_selection`, which keeps the
// shadow work and its registers out of the lights pass's loop over every light.

// Whether this pipeline reads contact shadows.
override CONTACT_MARCHED: bool = true;

// The four half-size contact texels around a pixel and their weights: bilinear, times the closeness of their distance
// along the view to the pixel's, so an edge never takes the other side. The weight is zero where nothing is drawn.
struct ContactNeighbours {
  base: vec2<i32>,
  weights: vec4<f32>,
}

fn contact_neighbours(pixel: vec2<f32>, distance: f32) -> ContactNeighbours {
  let last: vec2<i32> = vec2<i32>(textureDimensions(light_contact)) - 1;
  let base: vec2<f32> = floor(pixel / 2.0);
  let fraction: vec2<f32> = (pixel - base * 2.0) * 0.5;
  var weights: vec4<f32> = vec4<f32>(0.0);

  for (var corner: u32 = 0u; corner < 4u; corner++) {
    let offset: vec2<f32> = vec2<f32>(f32(corner & 1u), f32(corner >> 1u));
    let marched: vec2<i32> = contact_texel(min(vec2<i32>(base + offset), last));
    let depth: f32 = textureLoad(depth_target, marched, 0);
    let there: f32 = -camera_view_position(vec2<f32>(marched) + 0.5, max(depth, 1e-7)).z;
    let bilinear: f32 = mix(1.0 - fraction.x, fraction.x, offset.x) * mix(1.0 - fraction.y, fraction.y, offset.y);
    let difference: f32 = abs(there - distance) / max(distance, 1e-3);

    weights[corner] = select(0.0, bilinear / (difference * difference + 1e-3), depth > 0.0);
  }

  return ContactNeighbours(vec2<i32>(base), weights);
}

// Returns the share of the light at record `item` kept by its contact shadow, a weighted mean over the neighbours that
// marched towards it, or 1 where none did.
fn contact_seen(neighbours: ContactNeighbours, item: u32, layers: u32) -> f32 {
  let last: vec2<i32> = vec2<i32>(textureDimensions(light_contact)) - 1;
  var sum: f32 = 0.0;
  var weights: f32 = 0.0;

  for (var corner: u32 = 0u; corner < 4u; corner++) {
    let weight: f32 = neighbours.weights[corner];

    if (weight <= 0.0) {
      continue;
    }

    let at: vec2<i32> = min(neighbours.base + vec2<i32>(i32(corner & 1u), i32(corner >> 1u)), last);

    for (var layer: u32 = 0u; layer < layers; layer++) {
      let slots: vec4<u32> = textureLoad(light_contact, at, layer, 0);
      let found: vec4<bool> = (slots >> vec4<u32>(16u)) == vec4<u32>(item);

      if (any(found)) {
        let slot: u32 = dot(select(vec4<u32>(0u), slots & vec4<u32>(0xffffu), found), vec4<u32>(1u));

        sum += f32(slot) / 65535.0 * weight;
        weights += weight;
        break;
      }
    }
  }

  return select(1.0, sum / weights, weights > 0.0);
}

// A workgroup a quarter of a listed tile.
@compute @workgroup_size(8, 8)
fn cs_visibility(
  @builtin(workgroup_id) group: vec3<u32>,
  @builtin(local_invocation_id) local: vec3<u32>,
) {
  let entry: u32 = group.y * LIGHT_TILE_ROW + group.x;

  if (entry >= light_tile_args[LIGHT_TILE_COUNT]) {
    return;
  }

  let id: vec2<u32> = light_tile_quarter(screen_tile(light_tiles[entry]), group.z) + local.xy;

  if (any(id >= vec2<u32>(camera.viewport.xy))) {
    return;
  }

  let texel: vec2<i32> = vec2<i32>(id);
  let clip: vec2<f32> = vec2<f32>(id) + 0.5;
  let depth: f32 = textureLoad(depth_target, texel, 0);

  // The lights pass skips a pixel with nothing drawn.
  if (depth <= 0.0 || lights.count == 0u) {
    return;
  }

  let threshold: f32 = textureLoad(light_threshold, threshold_texel(texel, textureDimensions(light_threshold)), 0).r;
  let pixel: LitPixel = lit_pixel_by(clip, texel, depth, select(0u, contact.lights, CONTACT_MARCHED), threshold);
  let layers: u32 = textureNumLayers(light_contact);
  var seen: array<f32, VISIBILITY_SLOTS> = array<f32, VISIBILITY_SLOTS>(1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0);
  var slot: u32 = 0u;
  var contacted: u32 = 0u;
  var has_neighbours: bool = false;
  var neighbours: ContactNeighbours;
  let is_soft: bool = lights.shadow_filter == 1u;
  var plane: vec3<f32> = vec3<f32>(0.0);
  var has_plane: bool = false;

  for (var index: u32 = 0u; index < counts[pixel.cluster] && slot < VISIBILITY_SLOTS; index++) {
    let item: u32 = items[pixel.cluster * LIGHT_CLUSTER_CAPACITY + index];
    let record: LightRecord = records[item];
    let light: ReachingLight = reaching_light(pixel, record);

    if (!light.is_shadowed || !is_reaching(record, light)) {
      continue;
    }

    // Only the soft filter follows the surface, and most pixels have no shadowed light.
    if (is_soft && !has_plane) {
      plane = screen_plane_normal(depth_target, texel, clip, pixel.position);
      has_plane = true;
    }

    let is_contacted: bool = take_contact(pixel, light, &contacted);
    var visible: f32 = translucent_light_shadow(shadow_atlas, shadow_translucents, shadow_sampler, record,
      light.to_point, pixel.normal, plane, record.axis.w > -1.0, is_soft);

    // Take the lesser of the shadow and the contact shadow, as for the sun, so a soft edge both draw is not darkened
    // twice.
    if (is_contacted && visible > 0.0) {
      if (!has_neighbours) {
        neighbours = contact_neighbours(floor(clip), -pixel.position.z);
        has_neighbours = true;
      }

      visible = min(visible, contact_seen(neighbours, item, layers));
    }

    seen[slot] = visible;
    slot++;
  }

  if (slot > 0u) {
    textureStore(light_visibility_out, texel, 0, vec4<f32>(seen[0], seen[1], seen[2], seen[3]));
  }

  if (slot > VISIBILITY_LAYER_SLOTS) {
    textureStore(light_visibility_out, texel, 1, vec4<f32>(seen[4], seen[5], seen[6], seen[7]));
  }
}
