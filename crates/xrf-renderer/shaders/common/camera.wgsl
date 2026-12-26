#import "common/gbuffer_flags"

// Camera and per-frame switches of a viewport (`CameraUniform`), and the conversions between its spaces.
#import "generated/structs"

@group(0) @binding(0) var<uniform> camera: Camera;

// Returns the scale on a texture coordinate's derivatives that applies the camera's mip bias, `output.y`.
fn texture_footprint_scale() -> f32 {
  return exp2(camera.output.y);
}

// Returns whether the selection names a cluster drawn in a place.
fn is_selected(entry: vec2<u32>) -> bool {
  let selection: vec4<u32> = camera.selection;

  if (selection.x == 0u || (selection.y != 0xffffffffu && entry.y != selection.y)) {
    return false;
  }

  // A binary search finds the last run starting at or before the cluster, the only one that can hold it.
  var low: u32 = 0u;
  var high: u32 = selection.z;

  while (low < high) {
    let middle: u32 = (low + high) / 2u;

    if (selection_run(middle).x <= entry.x) {
      low = middle + 1u;
    } else {
      high = middle;
    }
  }

  return low > 0u && entry.x < selection_run(low - 1u).y;
}

// Returns a run of the selection by its index.
fn selection_run(index: u32) -> vec2<u32> {
  let row: vec4<u32> = camera.selection_runs[index / 2u];

  return select(row.xy, row.zw, index % 2u == 1u);
}

// Bits of the surfaces in `switches.w`: the engines' steep parallax; the parallax, normal map and height map debug
// views; parallax occlusion; the sampled mip debug view; and the terrain's details read by hex tiles
// (`RenderTerrainTiling::HexTiling`). A debug view replaces the albedo.
const SURFACES_STEEP: u32 = 1u;
const SURFACES_PARALLAX_SHOWN: u32 = 2u;
const SURFACES_NORMAL_MAPS_SHOWN: u32 = 4u;
const SURFACES_HEIGHT_MAPS_SHOWN: u32 = 8u;
const SURFACES_PARALLAX_OCCLUSION: u32 = 16u;
const SURFACES_MIP_SHOWN: u32 = 32u;
const SURFACES_TERRAIN_HEX_TILED: u32 = 64u;

fn has_surfaces_bit(bit: u32) -> bool {
  return (u32(camera.switches.w) & bit) != 0u;
}

// Output of the sun and the lamps into the light target (`output.z`, `LightView`). The cascades view shows the sun's
// cascade, from one, and how much of the sun arrives. The lights per cluster view shows the lamps' count in their
// cluster. The overdraw view shows neither.
const LIGHT_VIEW_LIGHT: u32 = 0u;
const LIGHT_VIEW_CASCADES: u32 = 1u;
const LIGHT_VIEW_LIGHTS_PER_CLUSTER: u32 = 2u;
const LIGHT_VIEW_OVERDRAW: u32 = 3u;

fn light_view() -> u32 {
  return u32(camera.output.z);
}

// Albedo of every surface drawn as clay: a mid grey, light enough to read the shading on.
const CLAY_ALBEDO: f32 = 0.5;

// Returns the colour of an untextured surface: clay, or its tint.
fn untextured_color(tint: vec3<f32>) -> vec3<f32> {
  return select(tint, vec3<f32>(CLAY_ALBEDO), camera.modes.w > 0.5);
}

// Returns the screen motion of a surface's point since the last frame, each position taken through its own frame's
// unjittered camera. It is the current less the previous position in texture coordinates, `y` down.
fn camera_motion(world: vec3<f32>, previous_world: vec3<f32>) -> vec2<f32> {
  let current: vec4<f32> = camera.motion_current * vec4<f32>(world, 1.0);
  let previous: vec4<f32> = camera.motion_previous * vec4<f32>(previous_world, 1.0);

  return (current.xy / current.w - previous.xy / previous.w) * vec2<f32>(0.5, -0.5);
}

// Returns whether the view draws first-person places (`first_person.w`). Only a viewport's own camera and the narrowed
// camera of its pick do; a shadow's or a capture's leaves them out.
fn camera_draws_first_person() -> bool {
  return camera.first_person.w > 0.5;
}

// Returns the world position of a first-person place's point in eye space, for this frame's or the last frame's `view`.
//
// The point moves out across the view by the first-person lens's magnification over the camera's (`first_person.x`), so
// the camera sees it where the first-person lens would, at the same distance. A view is rigid, so its inverse is its
// rotation transposed.
fn camera_first_person_world(eye: vec3<f32>, view: mat4x4<f32>) -> vec3<f32> {
  let magnified: vec3<f32> = vec3<f32>(eye.xy * camera.first_person.x, eye.z);
  let rotation: mat3x3<f32> = mat3x3<f32>(view[0].xyz, view[1].xyz, view[2].xyz);

  return transpose(rotation) * (magnified - view[3].xyz);
}

// Returns a first-person place's clip position, its depth moved into the nearest share of the range (`first_person.y`),
// in front of everything the camera sees, as X-Ray's `rmNear` does for hud models.
//
// The depth within that share is the reversed `near / distance` of the first-person lens's near plane
// (`first_person.z`), and nothing nearer is drawn. A view that draws no first-person places collapses the position.
fn camera_first_person_clip(clip: vec4<f32>) -> vec4<f32> {
  if (!camera_draws_first_person()) {
    return vec4<f32>(0.0);
  }

  let share: f32 = camera.first_person.y;

  return vec4<f32>(clip.xy, clip.w * (1.0 - share) + share * camera.first_person.z, clip.w);
}

// Returns the distance along the view for a reversed depth that may belong to a first-person place, whose depth
// `camera_first_person_clip` left in the nearest share of the range.
fn camera_first_person_distance(depth: f32) -> f32 {
  let share: f32 = camera.first_person.y;
  let past_share: f32 = depth - (1.0 - share);

  if (past_share > 0.0) {
    return share * camera.first_person.z / past_share;
  }

  return camera_view_distance(depth);
}

// Returns the world point under a viewport position at a reversed depth, where one is the near plane.
fn camera_unproject(ndc: vec2<f32>, depth: f32) -> vec3<f32> {
  let point: vec4<f32> = camera.inverse_view_projection * vec4<f32>(ndc, depth, 1.0);

  return point.xyz / point.w;
}

// Returns whether the camera's lens is orthographic, as a level map's is: its projection leaves `w` unchanged.
fn camera_is_orthographic() -> bool {
  return camera.projection[3][3] == 1.0;
}

// Returns the distance along the view for a reversed depth, by the lens's depth terms.
fn camera_view_distance(depth: f32) -> f32 {
  if (camera_is_orthographic()) {
    return (camera.projection[3][2] - depth) / camera.projection[2][2];
  }

  return camera.projection[3][2] / (depth + camera.projection[2][2]);
}

// Returns the camera's viewing direction through a view space point: from the eye, or the view's forward for an
// orthographic lens.
fn camera_view_ray(position: vec3<f32>) -> vec3<f32> {
  if (camera_is_orthographic()) {
    return vec3<f32>(0.0, 0.0, -1.0);
  }

  return normalize(position);
}

// Returns the camera's viewing direction through a world point: from the eye, or the view's forward for an orthographic
// lens.
fn camera_world_ray(world: vec3<f32>) -> vec3<f32> {
  if (camera_is_orthographic()) {
    return -normalize(vec3<f32>(camera.view[0][2], camera.view[1][2], camera.view[2][2]));
  }

  return normalize(world - camera.position.xyz);
}

// Returns the metres one pixel of the viewport's height spans at a distance along the view. An orthographic lens spans
// the same at every distance.
fn camera_pixel_footprint(distance: f32) -> f32 {
  let pixel: f32 = 2.0 / (camera.projection[1][1] * camera.viewport.y);

  return select(distance * pixel, pixel, camera_is_orthographic());
}

// Returns the view space point under a pixel of the viewport's own targets at a reversed depth, where one is the near
// plane.
fn camera_view_position(pixel: vec2<f32>, depth: f32) -> vec3<f32> {
  let size: vec2<f32> = camera.viewport.xy;
  let ndc: vec2<f32> = vec2<f32>(pixel.x / size.x * 2.0 - 1.0, 1.0 - pixel.y / size.y * 2.0);
  let point: vec4<f32> = camera.inverse_projection * vec4<f32>(ndc, depth, 1.0);

  return point.xyz / point.w;
}
