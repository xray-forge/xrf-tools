#import "common/contact_march"
#import "frame/light_selection"
#import "generated/frame/light_contact"
#import "generated/frame/light_tiles"
#import "frame/light_tiles"

// Contact shadows towards the lights at half the frame's size. From the first pixel of each 2x2, a ray is marched over
// the frame's depth (`common/contact_march`) towards each of the strongest lights that reach it, stopping short of the
// light.
//
// Each march takes the next slot: the light's record in the high half, the share of its light kept in the low half. The
// visibility pass upsamples them by depth, light by light. A second target keeps the least weight of a marched light,
// so the full-size passes find the same lights without sorting again.

// Metres a contact ray stops short of its light, so the lamp's glass and housing cast nothing.
const CONTACT_CLEARANCE: f32 = 0.2;

// Fade of a contact hit over the back half of the thickness, from 0 to 1. At 1, a ray passing behind a thin board, such
// as a table's back edge near the wall, is not taken to be inside it.
const CONTACT_FALLOFF: f32 = 1.0;

// Spacing of a light ray's reads relative to the sun's at its full reach: at most half the sun's reads, and fewer for a
// shorter span.
const CONTACT_SPACING: f32 = 2.0;

// A workgroup a listed tile, half the tile's pixels a side.
@compute @workgroup_size(8, 8)
fn cs_light_contact(
  @builtin(workgroup_id) group: vec3<u32>,
  @builtin(local_invocation_id) local: vec3<u32>,
) {
  let entry: u32 = group.y * LIGHT_TILE_ROW + group.x;

  if (entry >= light_tile_args[LIGHT_TILE_COUNT]) {
    return;
  }

  let id: vec2<u32> = screen_tile(light_tiles[entry]) * (LIGHT_TILE / 2u) + local.xy;

  if (any(id >= textureDimensions(light_contact_out))) {
    return;
  }

  let texel: vec2<i32> = contact_texel(vec2<i32>(id));
  let clip: vec2<f32> = vec2<f32>(texel) + 0.5;
  let depth: f32 = textureLoad(depth_target, texel, 0);
  var slots: array<u32, MAX_CONTACT_LIGHTS> = array<u32, MAX_CONTACT_LIGHTS>(NO_CONTACT, NO_CONTACT, NO_CONTACT,
    NO_CONTACT, NO_CONTACT, NO_CONTACT, NO_CONTACT, NO_CONTACT);
  var threshold: f32 = 0.0;

  if (depth > 0.0 && lights.count > 0u) {
    let pixel: LitPixel = lit_pixel(clip, texel, depth, contact.lights);
    threshold = pixel.threshold;
    let step_pixels: f32 = contact.reach / f32(max(contact.steps, 1u)) * CONTACT_SPACING;
    var contacted: u32 = 0u;
    var plane_normal: vec3<f32> = vec3<f32>(0.0);

    for (var index: u32 = 0u; index < counts[pixel.cluster] && contacted < pixel.contact_count; index++) {
      let item: u32 = items[pixel.cluster * LIGHT_CLUSTER_CAPACITY + index];
      let record: LightRecord = records[item];
      let light: ReachingLight = reaching_light(pixel, record);

      if (!is_reaching(record, light)) {
        continue;
      }

      let slot: u32 = contacted;

      if (!take_contact(pixel, light, &contacted)) {
        continue;
      }

      let to_light_point: vec3<f32> = record.position.xyz - pixel.position;
      let reach: f32 = length(to_light_point);

      if (slot == 0u) {
        plane_normal = screen_plane_normal(depth_target, texel, clip, pixel.position);
      }

      // Leaves block a lamp's light whole, as in its shadow map.
      let lit: f32 = contact_lit(depth_target, material_target, contact, clip, pixel.position, plane_normal,
        to_light_point / reach,
        min(contact.length, reach - CONTACT_CLEARANCE), CONTACT_FALLOFF, step_pixels, 1.0);

      slots[slot] = contact_slot(item, lit);
    }
  }

  textureStore(light_threshold_out, id, vec4<f32>(threshold));
  textureStore(light_contact_out, id, 0, vec4<u32>(slots[0], slots[1], slots[2], slots[3]));

  if (textureNumLayers(light_contact_out) > 1u) {
    textureStore(light_contact_out, id, 1, vec4<u32>(slots[4], slots[5], slots[6], slots[7]));
  }
}
