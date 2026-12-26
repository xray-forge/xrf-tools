#import "common/camera"
#import "common/depth_plane"
#import "generated/structs"

// Lighting of a view space point by a local light, shared by the lights pass and a traced hit: falloff, a spot's cone
// and projector, and shadows from the atlas. `feature/lighting/lights/records/light_record.rs` writes the record.

// Virtual offset along the normal that `accum_base` applies with the optimised G-buffer: `gbd.P += gbd.N * 0.015`.
const VIRTUAL_OFFSET: f32 = 0.015;

// Size of a shadow atlas texel in texture coordinates.
const ATLAS_TEXEL: f32 = 1.0 / 4096.0;

// Offset of a point along its normal before its depth is compared, in texels of its face.
const NORMAL_OFFSET: f32 = 1.0;

// Distance of `shadow_hw`'s four taps from the point, in atlas texels: `KERNEL`.
const SHADOW_KERNEL: f32 = 0.6;

// Scale and per-filter bias applied to the point's depth before the comparison: `r2_ls_depth_scale`,
// `r2_ls_depth_bias`.
const DEPTH_SCALE: f32 = 1.00001;
const ENGINE_BIAS: f32 = -0.0003;
const SOFT_BIAS: f32 = -0.001;

// Blocker search step, also the largest penumbra radius, and the least one, in texels: `PCSS_PIXEL` and
// `PCSS_PIXEL_MIN`.
const PCSS_PIXEL: f32 = 5.0;
const PCSS_PIXEL_MIN: f32 = 1.0;

// First twelve points of the extended engine's `poissonDisk`, which its `shadow_pcss` takes at its default quality.
const POISSON_DISK: array<vec2<f32>, 12> = array<vec2<f32>, 12>(
  vec2<f32>(0.0617981, 0.07294159),
  vec2<f32>(0.6470215, 0.7474022),
  vec2<f32>(-0.5987766, -0.7512833),
  vec2<f32>(-0.693034, 0.6913887),
  vec2<f32>(0.6987045, -0.6843052),
  vec2<f32>(-0.9402866, 0.04474335),
  vec2<f32>(0.8934509, 0.07369385),
  vec2<f32>(0.1592735, -0.9686295),
  vec2<f32>(-0.05664673, 0.995282),
  vec2<f32>(-0.1203411, -0.1301079),
  vec2<f32>(0.1741608, -0.1682285),
  vec2<f32>(-0.09369049, 0.3196758)
);

// Direction, up and right (`direction x up`) of a point light's six faces, along the world's axes.
const POINT_DIRECTIONS: array<vec3<f32>, 6> = array<vec3<f32>, 6>(
  vec3<f32>(1.0, 0.0, 0.0),
  vec3<f32>(-1.0, 0.0, 0.0),
  vec3<f32>(0.0, 1.0, 0.0),
  vec3<f32>(0.0, -1.0, 0.0),
  vec3<f32>(0.0, 0.0, 1.0),
  vec3<f32>(0.0, 0.0, -1.0)
);
const POINT_UPS: array<vec3<f32>, 6> = array<vec3<f32>, 6>(
  vec3<f32>(0.0, 1.0, 0.0),
  vec3<f32>(0.0, 1.0, 0.0),
  vec3<f32>(0.0, 0.0, -1.0),
  vec3<f32>(0.0, 0.0, 1.0),
  vec3<f32>(0.0, 1.0, 0.0),
  vec3<f32>(0.0, 1.0, 0.0)
);
const POINT_RIGHTS: array<vec3<f32>, 6> = array<vec3<f32>, 6>(
  vec3<f32>(0.0, 0.0, 1.0),
  vec3<f32>(0.0, 0.0, -1.0),
  vec3<f32>(-1.0, 0.0, 0.0),
  vec3<f32>(-1.0, 0.0, 0.0),
  vec3<f32>(-1.0, 0.0, 0.0),
  vec3<f32>(1.0, 0.0, 0.0)
);

// Cotangent of half an omni part's widened cone: a quarter turn plus `tan_shift`.
const POINT_SCALE: f32 = 0.94070607;

// Returns `plight_local`'s falloff, by the squared distance from the light, which reaches zero at 95% of its range.
fn light_falloff(record: LightRecord, to_point: vec3<f32>) -> f32 {
  return saturate(1.0 - dot(to_point, to_point) * record.position.w);
}

// Intensity of the inverse square falloff, as a share of a light's colour at the square of its reach.
//
// It gives as much light within the reach as the engine's falloff, over the reach's share `x`:
// `∫(1 - x²)x² dx / ∫(1 - x⁴)² dx = (2 / 15) / (32 / 45) = 3 / 16`. Matched a third of the way out instead (0.10125), a
// room lit from past that point is 1.1 stops under the authored levels; matched by energy, 0.35.
const LIGHT_ENERGY_SHARE: f32 = 0.1875;

// Returns the share of a light's colour that reaches a point within its reach.
//
// By default it is the engine's falloff, `1 - d²/r²`, by which the game's lamps are placed and tuned. With
// `is_inverse_square` it is the inverse square from the light's bulb (`shadow.w`, its radius squared), windowed to zero
// at the reach (Karis, "Real Shading in Unreal Engine 4", SIGGRAPH 2013, the bulb in place of his one), at
// `LIGHT_ENERGY_SHARE`.
//
// `spread` is the radius in metres of a volume lit through one point, such as a froxel's cell: the light stops growing
// within it, as within its bulb. A directional light (`position.w` zero) has no falloff.
fn light_share(record: LightRecord, to_point: vec3<f32>, is_inverse_square: bool, spread: f32) -> f32 {
  let reach: f32 = dot(to_point, to_point) * record.position.w;

  if (!is_inverse_square || record.position.w <= 0.0) {
    return saturate(1.0 - reach);
  }

  let window: f32 = saturate(1.0 - reach * reach);

  let nearest: f32 = max(record.shadow.w, spread * spread);

  return LIGHT_ENERGY_SHARE * window * window / max(max(reach, nearest * record.position.w), 1e-12);
}

// Returns whether a point is outside a spot's cone or behind its apex; always false for a light without a cone.
fn is_outside_cone(record: LightRecord, to_point: vec3<f32>) -> bool {
  let along: f32 = dot(to_point, record.axis.xyz);

  return record.axis.w > -1.0 && (along <= 0.0 || along < record.axis.w * length(to_point));
}

// Returns the projector coordinate of a point within a spot's cone. It is clamped half a texel of a `size` texture
// inside the edges, because the bindless array's sampler repeats.
fn projector_uv(record: LightRecord, to_point: vec3<f32>, size: vec2<f32>) -> vec2<f32> {
  let across: vec2<f32> = vec2<f32>(dot(to_point, record.right.xyz), dot(to_point, record.up.xyz));
  let edge: vec2<f32> = 0.5 / size;

  return clamp(face_uv(across, dot(to_point, record.axis.xyz), record.right.w), edge, 1.0 - edge);
}

// Compares with hardware filtering between the four texels around a point: lit where the stored reversed depth is no
// nearer than the reference.
fn compared_texels(atlas: texture_depth_2d, compare: sampler_comparison, at: vec2<f32>, reference: f32) -> f32 {
  return textureSampleCompareLevel(atlas, compare, at * ATLAS_TEXEL, reference);
}

// Returns the radius in texels of the penumbra that the light's bulb casts at a point behind a caster at engine depth
// `blocker`.
//
// It goes by distances. The engine takes the difference of the stored depths, which grows so fast near a light that
// every shadow there is blurred to the full.
fn penumbra_radius(place: ShadowPlace, blocker: f32) -> f32 {
  let caster: f32 = place.far * place.near / (place.far - blocker * (place.far - place.near));
  let width: f32 = place.bulb * (place.distance - caster) / caster;

  return clamp(width / place.texel, PCSS_PIXEL_MIN, PCSS_PIXEL);
}

// Returns the light by the extended engine's `shadow_pcss`. It searches nine texels five apart for blockers: none is
// fully lit and nine fully dark. Otherwise it filters over a penumbra that widens with the blockers' distance from the
// point (`penumbra_radius`).
//
// Each texel is compared with the depth of the point's own surface there (`surface_depth`), which the engine does not
// do. Without it a floor seen at a slant shadows itself, and a lamp's downward face, which sees the floor straight on,
// shows as a lit square.
fn penumbra_lit(atlas: texture_depth_2d, compare: sampler_comparison, place: ShadowPlace) -> f32 {
  // Most the surface's depth changes to a texel that a comparison reads about its place.
  let residual: f32 = abs(place.slope.x) + abs(place.slope.y);
  let texel_centre: vec2<f32> = floor(place.centre) + 0.5;
  var found: f32 = 0.0;
  var blockers: f32 = 0.0;

  for (var row: i32 = -1; row <= 1; row++) {
    for (var column: i32 = -1; column <= 1; column++) {
      let at: vec2<f32> = clamp(texel_centre + vec2<f32>(f32(column), f32(row)) * PCSS_PIXEL, place.least, place.most);
      // The atlas holds depth reversed; the engine's own is its complement.
      let stored: f32 = 1.0 - textureLoad(atlas, vec2<i32>(floor(at)), 0);
      let is_blocker: f32 = 1.0 - step(surface_depth(place, at) - 0.0001, stored);

      blockers += is_blocker;
      found += stored * is_blocker;
    }
  }

  if (blockers >= 9.0) {
    return 0.0;
  }

  if (blockers < 1.0) {
    return 1.0;
  }

  let blocker: f32 = found / blockers;
  let radius: f32 = penumbra_radius(place, blocker);
  var total: f32 = 0.0;

  for (var index: u32 = 0u; index < 12u; index++) {
    let at: vec2<f32> = clamp(place.centre + POISSON_DISK[index] * radius, place.least, place.most);

    total += compared_texels(atlas, compare, at, 1.0 - surface_depth(place, at) + residual);
  }

  return total / 12.0;
}

// Place of a point in a shadowed light's map: the point in atlas texels (`centre`), the bounds of its face's square,
// half a texel inside its edges (`least`, `most`), its engine depth after the scale and bias (`moved`, `0` near), how
// that depth changes a texel across and down along the point's surface (`slope`), and the face's fade. In metres, the
// range of the face's depth (`near`, `far`), the point's distance along its axis, the width of a texel there and the
// radius of the light's bulb.
struct ShadowPlace {
  centre: vec2<f32>,
  least: vec2<f32>,
  most: vec2<f32>,
  moved: f32,
  slope: vec2<f32>,
  fade: f32,
  near: f32,
  far: f32,
  distance: f32,
  texel: f32,
  bulb: f32,
}

// Returns the depth of the point's own surface at another place of its map. Where the surface recedes the point's own
// depth is kept: a surface behind the point cannot shadow it, and the plane may run on through a wall that stands there.
fn surface_depth(place: ShadowPlace, at: vec2<f32>) -> f32 {
  return place.moved + min(dot(place.slope, at - place.centre), 0.0);
}

// Returns how a plane's inverse depth changes across and down a light's map (`face_uv`), which is even over the map.
// The plane is given by its unit normal and passes through `point`, relative to the light, which it faces.
fn plane_slope(point: vec3<f32>, plane: vec3<f32>, right: vec3<f32>, up: vec3<f32>, scale: f32) -> vec2<f32> {
  return vec2<f32>(dot(plane, right), -dot(plane, up)) * 2.0 / (scale * min(dot(plane, point), -1e-4));
}

// Returns a face's square of the shadow atlas. The indices are constant because indexing the faces by a runtime value
// keeps the whole record in scratch memory.
fn face_rect(record: LightRecord, face: u32) -> vec4<f32> {
  var rect: vec4<f32> = record.faces[0];

  if (face == 1u) {
    rect = record.faces[1];
  } else if (face == 2u) {
    rect = record.faces[2];
  } else if (face == 3u) {
    rect = record.faces[3];
  } else if (face == 4u) {
    rect = record.faces[4];
  } else if (face == 5u) {
    rect = record.faces[5];
  }

  return rect;
}

// Returns the face of a point light's map for a point relative to the light along the world's axes, by its longest
// axis.
fn shadow_face(world: vec3<f32>) -> u32 {
  let size: vec3<f32> = abs(world);

  if (size.x >= size.y && size.x >= size.z) {
    return select(1u, 0u, world.x > 0.0);
  } else if (size.y >= size.z) {
    return select(3u, 2u, world.y > 0.0);
  }

  return select(5u, 4u, world.z > 0.0);
}

// Returns the share of a shadowed light that its map passes where nothing shadows it: the fade of the face holding a
// point relative to the light along the world's axes. A point light's faces fade separately, as the engine's omni parts
// do.
fn shadow_fade(record: LightRecord, world: vec3<f32>) -> f32 {
  return face_rect(record, select(shadow_face(world), 0u, record.axis.w > -1.0)).w;
}

// Returns a point's place in a shadowed light's map, the point moved along its normal by a texel of the face. A point
// light's face is found in world space (`shadow_face`), and a spot's only one is in view space.
//
// `plane` is the normal of the point's surface as it stands, never a bumped one, whose tilt the surface's depth does not
// have. It is followed where it faces the light and agrees with the shading `normal`; a point in the air has neither.
fn shadow_place(record: LightRecord, to_point: vec3<f32>, normal: vec3<f32>, plane: vec3<f32>, is_spot: bool,
  is_soft: bool) -> ShadowPlace {
  var face: u32 = 0u;
  var right: vec3<f32> = record.right.xyz;
  var up: vec3<f32> = record.up.xyz;
  var axis: vec3<f32> = record.axis.xyz;
  var point: vec3<f32> = to_point;
  var bent: vec3<f32> = normal;
  var flat_normal: vec3<f32> = plane;
  var scale: f32 = record.right.w;

  if (!is_spot) {
    let to_world: mat3x3<f32> = transpose(mat3x3<f32>(camera.view[0].xyz, camera.view[1].xyz, camera.view[2].xyz));
    let world: vec3<f32> = to_world * to_point;

    face = shadow_face(world);
    right = POINT_RIGHTS[face];
    up = POINT_UPS[face];
    axis = POINT_DIRECTIONS[face];
    point = world;
    bent = to_world * normal;
    flat_normal = to_world * plane;
    scale = POINT_SCALE;
  }

  let rect: vec4<f32> = face_rect(record, face);
  let side: f32 = rect.z / ATLAS_TEXEL;
  // Width in metres of a texel of the face at the point: the face's `2 / scale` of its depth over its texels.
  let reach: f32 = dot(point, axis) * 2.0 / (scale * (side - 2.0));
  let shifted: vec3<f32> = point + bent * reach * NORMAL_OFFSET;
  let across: vec2<f32> = vec2<f32>(dot(shifted, right), dot(shifted, up));
  let along: f32 = dot(shifted, axis);
  let near: f32 = record.shadow.x;
  let far: f32 = record.shadow.y;
  let depth: f32 = max(along, near);
  // Depth as the engine stores it, `0` near and `1` far, adjusted as in `m_TexelAdjust`. The atlas holds depth
  // reversed, `1` near.
  let moved: f32 = far * (depth - near) / (depth * (far - near)) * DEPTH_SCALE + select(ENGINE_BIAS, SOFT_BIAS, is_soft);
  let is_followed: bool = dot(flat_normal, point) < 0.0 && dot(flat_normal, bent) > RECEIVER_PLANE_AGREES;
  // The stored depth falls by `far * near / (far - near)` of the inverse depth.
  let slope: vec2<f32> = select(vec2<f32>(0.0), plane_slope(point, flat_normal, right, up, scale), is_followed) *
    far * near / ((near - far) * (side - 2.0));
  let uv: vec2<f32> = face_uv(across, along, scale);
  // In atlas texels. The face maps into its square one texel in, and each tap is kept inside the square.
  let corner: vec2<f32> = rect.xy / ATLAS_TEXEL;

  return ShadowPlace(corner + 1.0 + uv * (side - 2.0), corner + 0.5, corner + side - 0.5, moved, slope, rect.w,
    near, far, depth, reach, sqrt(record.shadow.w));
}

// Returns one of `shadow_hw`'s four taps about a point of the atlas, kept inside its face's square.
fn shadow_tap(place: ShadowPlace, tap: u32) -> vec2<f32> {
  let offset: vec2<f32> = vec2<f32>(f32(tap & 1u) * 2.0 - 1.0, f32(tap >> 1u) * 2.0 - 1.0) * SHADOW_KERNEL;

  return clamp(place.centre + offset, place.least, place.most);
}

// Returns the share of a shadowed light that a map passes at a point's `place`, without the face's fade, by
// `shadow_hw`'s filter or, with `is_soft`, by `shadow_pcss`'s.
fn place_lit(atlas: texture_depth_2d, compare: sampler_comparison, place: ShadowPlace, is_soft: bool) -> f32 {
  if (is_soft) {
    return penumbra_lit(atlas, compare, place);
  }

  let reference: f32 = 1.0 - place.moved;
  var lit: f32 = 0.0;

  for (var tap: u32 = 0u; tap < 4u; tap++) {
    lit += compared_texels(atlas, compare, shadow_tap(place, tap), reference);
  }

  return lit / 4.0;
}

// Returns the share of a shadowed light that reaches a point past its opaque casters.
fn light_shadow(
  atlas: texture_depth_2d,
  compare: sampler_comparison,
  record: LightRecord,
  to_point: vec3<f32>,
  normal: vec3<f32>,
  plane: vec3<f32>,
  is_spot: bool,
  is_soft: bool,
) -> f32 {
  let place: ShadowPlace = shadow_place(record, to_point, normal, plane, is_spot, is_soft);

  return place_lit(atlas, compare, place, is_soft) * place.fade;
}

// Returns `light_shadow` with the light's translucent casters too. They take their strength (`scatter.y`) of what their
// own map shadows, in the same square of `translucents`.
fn translucent_light_shadow(
  atlas: texture_depth_2d,
  translucents: texture_depth_2d,
  compare: sampler_comparison,
  record: LightRecord,
  to_point: vec3<f32>,
  normal: vec3<f32>,
  plane: vec3<f32>,
  is_spot: bool,
  is_soft: bool,
) -> f32 {
  let place: ShadowPlace = shadow_place(record, to_point, normal, plane, is_spot, is_soft);
  var lit: f32 = place_lit(atlas, compare, place, is_soft);

  if (record.scatter.y > 0.0 && lit > 0.0) {
    lit *= 1.0 - record.scatter.y * (1.0 - place_lit(translucents, compare, place, is_soft));
  }

  return lit * place.fade;
}

// Returns the texture coordinate of a point in a light's view, as in `m_Lmap`: `x` right, `y` up and `along` its
// direction, over the square the widened cone covers, `v` down.
fn face_uv(across: vec2<f32>, along: f32, scale: f32) -> vec2<f32> {
  return vec2<f32>(0.5) + across * scale / along * vec2<f32>(0.5, -0.5);
}
