enable wgpu_ray_query;

// Ray model on the GPU, and the share of light a shadow ray lets through it by the ray's rules (`RayRules`), matching
// the CPU.
//
// The share is the product over every face the ray crosses within its range. An opaque face stops the light. An alpha
// face lets `1 - alpha` or `1 - alpha²` through, its alpha read at the nearest texel and wrapped as the SDK wraps it.
// Faces that pass light are not in the structure.
//
// The structure holds two geometries, opaque and alpha, and the hardware ends a ray at the first opaque face. When the
// rules skip a face, or require the CPU's ray test because the device's watertight test also counts grazing crossings,
// that face is checked again. Only when it does not count is the ray walked a second time, with every face tested.
//
// Every shader that traces the ray model is compiled after this file and binds its own data in group 1
// (`RayGpuScene::create_pipelines`).

struct AlphaFace {
  corners: array<vec2<f32>, 3>,
  texture: u32,
  _pad: u32,
}

struct AlphaTexture {
  // Index of the texture's first byte in `alpha`.
  offset: u32,
  width: u32,
  height: u32,
  _pad: u32,
}

@group(0) @binding(0) var scene: acceleration_structure;
// Faces of the alpha geometry, by primitive index.
@group(0) @binding(1) var<storage, read> alpha_faces: array<AlphaFace>;
@group(0) @binding(2) var<storage, read> alpha_textures: array<AlphaTexture>;
// Texels of every alpha texture, one byte each, four to a word from the lowest byte, top row first.
@group(0) @binding(3) var<storage, read> alpha: array<u32>;
// Corners of the opaque and the alpha geometry, three floats a corner and nine a face, as in the structure.
@group(0) @binding(4) var<storage, read> opaque_corners: array<f32>;
@group(0) @binding(5) var<storage, read> alpha_corners: array<f32>;

// Rules of a ray (`RayRules::RULE_*`): a face stops it from either side instead of its front alone; an alpha texel lets
// `1 - alpha²` through instead of `1 - alpha`; the ray passes the face its skip code names; a face counts only when the
// CPU's ray test also meets it.
const RULE_BOTH_SIDES: u32 = 1u;
const RULE_SQUARED_ALPHA: u32 = 2u;
const RULE_SKIPPING: u32 = 4u;
const RULE_CPU_TEST: u32 = 8u;

// Least determinant of the CPU's ray test, `xrf_math::EPS`.
const EPS: f32 = 0.00001;

// Bit of a skip code that marks the alpha geometry, and the skip code that matches no face.
const ALPHA_GEOMETRY: u32 = 0x80000000u;
const NO_SKIP: u32 = 0xffffffffu;

// Returns the texel `coordinate` rounds to along a side of `size` texels. It wraps as the SDK does, taking an `int`'s
// remainder by an unsigned size (`ShadowTexture::get_texel`).
fn texel(coordinate: f32, size: u32) -> u32 {
  return bitcast<u32>(i32(floor(coordinate * f32(size) + 0.5))) % size;
}

// Returns the share of light an alpha face lets through at barycentrics `hit`, weighted `(1 - u - v, u, v)` as in the
// SDK.
fn alpha_transmittance(face: AlphaFace, hit: vec2<f32>, rules: u32) -> f32 {
  let weight: f32 = 1.0 - hit.x - hit.y;
  let coordinates: vec2<f32> = face.corners[0] * weight + face.corners[1] * hit.x + face.corners[2] * hit.y;
  let texture: AlphaTexture = alpha_textures[face.texture];
  let index: u32 = texture.offset + texel(coordinates.y, texture.height) * texture.width +
    texel(coordinates.x, texture.width);
  let opacity: f32 = f32((alpha[index / 4u] >> ((index % 4u) * 8u)) & 0xffu) / 255.0;

  return select(1.0 - opacity, 1.0 - opacity * opacity, (rules & RULE_SQUARED_ALPHA) != 0u);
}

// Returns corner `corner` of face `face` of the alpha or the opaque geometry.
fn get_corner(is_alpha: bool, face: u32, corner: u32) -> vec3<f32> {
  let at: u32 = face * 9u + corner * 3u;

  if (is_alpha) {
    return vec3<f32>(alpha_corners[at], alpha_corners[at + 1u], alpha_corners[at + 2u]);
  }

  return vec3<f32>(opaque_corners[at], opaque_corners[at + 1u], opaque_corners[at + 2u]);
}

// Runs the CPU's two-sided ray test (`Triangle::cross`, CDB's `TestRayTri`) on a face, with its arithmetic in the same
// order. Returns the barycentrics in `xy`, and 1 in `z` when the ray meets the face within `range` or 0 when it does
// not.
fn cross_face(is_alpha: bool, face: u32, origin: vec3<f32>, direction: vec3<f32>, range: f32) -> vec3<f32> {
  let first: vec3<f32> = get_corner(is_alpha, face, 0u);
  let edge1: vec3<f32> = get_corner(is_alpha, face, 1u) - first;
  let edge2: vec3<f32> = get_corner(is_alpha, face, 2u) - first;
  let pvec: vec3<f32> = cross(direction, edge2);
  let det: f32 = dot(edge1, pvec);

  if (det > -EPS && det < EPS) {
    return vec3<f32>(0.0);
  }

  let inverse: f32 = 1.0 / det;
  let tvec: vec3<f32> = origin - first;
  let u: f32 = dot(tvec, pvec) * inverse;

  if (!(u >= 0.0 && u <= 1.0)) {
    return vec3<f32>(0.0);
  }

  let qvec: vec3<f32> = cross(tvec, edge1);
  let v: f32 = dot(direction, qvec) * inverse;

  if (v < 0.0 || u + v > 1.0) {
    return vec3<f32>(0.0);
  }

  let distance: f32 = dot(edge2, qvec) * inverse;

  return vec3<f32>(u, v, select(0.0, 1.0, distance > 0.0 && distance <= range));
}

// Result of `walk` when the opaque face that ended the ray does not stop it.
const UNDECIDED: f32 = -1.0;

// Returns the share of light that passes from `origin` along `direction` within `range`, by `rules`. The face of skip
// code `skip` is passed when the rules allow it.
//
// The hardware ends the ray at an opaque face of its choosing, which is then checked against the rules. When it does
// not count, the result is `UNDECIDED`, since other faces may lie behind it. With `is_each_tested` every opaque face is
// checked before it is taken, which always decides but returns to the shader for each face.
fn walk(
  origin: vec3<f32>,
  direction: vec3<f32>,
  range: f32,
  skip: u32,
  rules: u32,
  is_each_tested: bool,
) -> f32 {
  let is_skipping: bool = (rules & RULE_SKIPPING) != 0u && skip != NO_SKIP;
  let is_cpu_test: bool = (rules & RULE_CPU_TEST) != 0u;
  // The SDK's culled ray test keeps the side the normal `(p1 - p0) x (p2 - p0)` points to, which the device calls the
  // front.
  var flags: u32 = RAY_FLAG_TERMINATE_ON_FIRST_HIT;

  if ((rules & RULE_BOTH_SIDES) == 0u) {
    flags |= RAY_FLAG_CULL_BACK_FACING;
  }

  if (is_each_tested) {
    flags |= RAY_FLAG_FORCE_NO_OPAQUE;
  }

  var transmittance: f32 = 1.0;
  var query: ray_query;

  rayQueryInitialize(&query, scene, RayDesc(flags, 0xffu, 0.0, range, origin, direction));

  while (rayQueryProceed(&query)) {
    let candidate: RayIntersection = rayQueryGetCandidateIntersection(&query);
    let is_alpha: bool = candidate.geometry_index != 0u;
    let code: u32 = select(candidate.primitive_index, ALPHA_GEOMETRY | candidate.primitive_index, is_alpha);

    if (is_skipping && code == skip) {
      continue;
    }

    var barycentrics: vec2<f32> = candidate.barycentrics;

    if (is_cpu_test) {
      let crossing: vec3<f32> = cross_face(is_alpha, candidate.primitive_index, origin, direction, range);

      if (crossing.z == 0.0) {
        continue;
      }

      barycentrics = crossing.xy;
    }

    if (!is_alpha) {
      return 0.0;
    }

    transmittance *= alpha_transmittance(alpha_faces[candidate.primitive_index], barycentrics, rules);

    // No later face gives light back.
    if (transmittance == 0.0) {
      return 0.0;
    }
  }

  let committed: RayIntersection = rayQueryGetCommittedIntersection(&query);

  if (committed.kind == RAY_QUERY_INTERSECTION_NONE) {
    return transmittance;
  }

  if (is_skipping && committed.primitive_index == skip) {
    return UNDECIDED;
  }

  if (is_cpu_test && cross_face(false, committed.primitive_index, origin, direction, range).z == 0.0) {
    return UNDECIDED;
  }

  return 0.0;
}

// Returns the share of light that passes from `origin` along `direction` within `range`, by `rules`. The face of skip
// code `skip` is passed when the rules allow it.
fn trace(origin: vec3<f32>, direction: vec3<f32>, range: f32, skip: u32, rules: u32) -> f32 {
  let transmittance: f32 = walk(origin, direction, range, skip, rules, false);

  if (transmittance != UNDECIDED) {
    return transmittance;
  }

  return walk(origin, direction, range, skip, rules, true);
}
