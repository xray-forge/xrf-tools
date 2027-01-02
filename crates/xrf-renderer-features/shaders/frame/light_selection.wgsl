#import "common/camera"
#import "common/octahedral"
#import "common/light_clusters"
#import "common/local_lights"
#import "generated/frame/lights"
#import "common/luminance"

// Selects a pixel's shadowed lights, identically in the visibility pass that shadows them and the lights pass that
// reads the result. The lights of the pixel's cluster are walked in order. Each one that reaches the pixel and casts a
// shadow takes the next visibility slot, four slots per layer of the visibility target.
//
// The contact shadows march only towards lights that cast a shadow (`contact_weight`). A light that casts none shines
// through walls and floors, so a march would darken it in patches, wherever the wall in between is on the screen.

// Most lights a pixel marches contact shadows towards, `RENDER_MAX_CONTACT_SHADOW_LIGHTS`.
const MAX_CONTACT_LIGHTS: u32 = 8u;

// Visibility slots per pixel and per layer of the target; a light past the last slot is unshadowed.
const VISIBILITY_SLOTS: u32 = 8u;
const VISIBILITY_LAYER_SLOTS: u32 = 4u;

// Value of a contact slot with no light.
const NO_CONTACT: u32 = 0xffffffffu;

// Returns the frame's texel that a half-size contact texel was marched from, the first of its 2x2.
fn contact_texel(marched: vec2<i32>) -> vec2<i32> {
  return min(marched * 2, vec2<i32>(camera.viewport.xy) - 1);
}

// Packs a contact slot: the light's record in the high half, the share of its light kept in the low half.
fn contact_slot(item: u32, lit: f32) -> u32 {
  return (item << 16u) | u32(round(saturate(lit) * 65535.0));
}

// A drawn pixel during light selection: its view space point and normal, the point offset from the surface that spots
// and shadowed lights use, its cluster, the most contact lights, and the least weight of one.
struct LitPixel {
  position: vec3<f32>,
  normal: vec3<f32>,
  offset: vec3<f32>,
  cluster: u32,
  contact_count: u32,
  threshold: f32,
}

// A light as it reaches a pixel: the vector from the light to the pixel, its falloff, whether it casts a shadow, and
// its weight for the contact shadows.
struct ReachingLight {
  to_point: vec3<f32>,
  falloff: f32,
  is_shadowed: bool,
  weight: f32,
}

// Builds a drawn pixel and finds the weight of its `contact_lights` strongest lights by sorting its cluster.
fn lit_pixel(clip: vec2<f32>, texel: vec2<i32>, depth: f32, contact_lights: u32) -> LitPixel {
  var pixel: LitPixel = lit_pixel_by(clip, texel, depth, contact_lights, 0.0);

  if (pixel.contact_count > 0u) {
    pixel.threshold = contact_threshold(pixel.cluster, pixel.contact_count, pixel.position, pixel.normal);
  }

  return pixel;
}

// Builds a drawn pixel that takes at most `contact_lights` contact lights, each of at least the weight `threshold`
// found by the light contact pass.
fn lit_pixel_by(clip: vec2<f32>, texel: vec2<i32>, depth: f32, contact_lights: u32, threshold: f32) -> LitPixel {
  let position: vec3<f32> = camera_view_position(clip, depth);
  let normal: vec3<f32> = octahedral_decode(textureLoad(normal_target, texel, 0).xy);
  let cluster: u32 = light_cluster(lights, clip / camera.viewport.xy, -position.z);

  return LitPixel(position, normal, position + normal * VIRTUAL_OFFSET, cluster,
    min(contact_lights, MAX_CONTACT_LIGHTS), threshold);
}

// Returns the half-size contact texel whose threshold a frame's texel uses.
fn threshold_texel(texel: vec2<i32>, size: vec2<u32>) -> vec2<i32> {
  return min(texel / 2, vec2<i32>(size) - 1);
}

// Evaluates a light of the pixel's cluster at the pixel.
fn reaching_light(pixel: LitPixel, record: LightRecord) -> ReachingLight {
  let is_spot: bool = record.axis.w > -1.0;
  let is_shadowed: bool = record.shadow.z > 0.0;
  // The point is offset for a spot and a shadowed face of a point light; an unshadowed point light takes it as it is.
  let to_point: vec3<f32> = select(pixel.position, pixel.offset, is_spot || is_shadowed) - record.position.xyz;
  let weight: f32 = select(0.0, contact_weight(record, pixel.position, pixel.normal), pixel.contact_count > 0u);

  return ReachingLight(to_point, light_falloff(record, to_point), is_shadowed, weight);
}

// Returns whether a light lights the pixel: within its range, and inside the cone of a spot.
fn is_reaching(record: LightRecord, light: ReachingLight) -> bool {
  return light.falloff > 0.0 && !is_outside_cone(record, light.to_point);
}

// Returns whether the contact shadows march towards a light, and counts it in `contacted`. A light is accepted when it
// has the least weight and the pixel's limit is not yet reached.
//
// The count is needed because a pixel whose normal differs from its neighbours' can have more lights above the shared
// threshold than the limit. The march and the visibility pass must both ask for every shadowed light that reaches, in
// the cluster's order, or their picks differ.
fn take_contact(pixel: LitPixel, light: ReachingLight, contacted: ptr<function, u32>) -> bool {
  let is_taken: bool = *contacted < pixel.contact_count && is_contact_marched(pixel, light);

  *contacted += select(0u, 1u, is_taken);

  return is_taken;
}

// Returns whether a light has the least weight for the contact shadows at a pixel.
fn is_contact_marched(pixel: LitPixel, light: ReachingLight) -> bool {
  return light.weight > 0.0 && light.weight >= pixel.threshold;
}

// Returns the weight that ranks lights for the contact shadows: falloff times luminance times the cosine to the normal,
// zero for a light that casts no shadow, outside a spot's cone or on a surface facing away.
fn contact_weight(record: LightRecord, position: vec3<f32>, normal: vec3<f32>) -> f32 {
  let to_point: vec3<f32> = position - record.position.xyz;
  let reach: f32 = length(to_point);
  let falloff: f32 = saturate(1.0 - dot(to_point, to_point) * record.position.w);
  let facing: f32 = saturate(-dot(normal, to_point) / max(reach, 1e-4));
  let along: f32 = dot(to_point, record.axis.xyz);
  let is_lit: bool = record.axis.w <= -1.0 || (along > 0.0 && along >= record.axis.w * reach);
  let brightness: f32 = max(luminance(record.color.rgb), 0.0);

  return select(0.0, falloff * brightness * facing, is_lit && record.shadow.z > 0.0);
}

// Returns the weight of the `count`th strongest light of the cluster at a point, or zero when the cluster holds no more
// than that, which accepts any light with some weight.
fn contact_threshold(cluster: u32, count: u32, position: vec3<f32>, normal: vec3<f32>) -> f32 {
  let held: u32 = counts[cluster];

  if (held <= count) {
    return 0.0;
  }

  // Insertion sort, strongest first.
  var strongest: array<f32, MAX_CONTACT_LIGHTS> = array<f32, MAX_CONTACT_LIGHTS>();

  for (var index: u32 = 0u; index < held; index++) {
    var weight: f32 = contact_weight(records[items[cluster * LIGHT_CLUSTER_CAPACITY + index]], position, normal);

    for (var rank: u32 = 0u; rank < MAX_CONTACT_LIGHTS; rank++) {
      let kept: f32 = strongest[rank];
      let is_heavier: bool = weight > kept;

      strongest[rank] = select(kept, weight, is_heavier);
      weight = select(weight, kept, is_heavier);
    }
  }

  return strongest[count - 1u];
}
