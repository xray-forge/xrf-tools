enable wgpu_binding_array;

#import "common/camera"
#import "common/relief"
#import "common/cut_out"
#import "common/octahedral"
#import "common/gloss"
#import "common/debug_colours"
#import "common/luminance"
#import "common/hex_tiling"
#import "static/normal_map"
#import "static/pulling"

// Draws static surfaces into the G-buffer, with vertices pulled by `static/pulling`.

@group(1) @binding(0) var textures: binding_array<texture_2d<f32>>;
@group(1) @binding(1) var texture_sampler: sampler;
// Size of each texture's file in texels, whose largest mips may not be resident; zero for a sequence.
@group(1) @binding(2) var<storage, read> texture_sizes: array<vec2<u32>>;

// Whether this pipeline draws a shadow map, where surfaces without a shadow collapse to nothing.
override IS_SHADOW_DRAW: bool = false;
// Whether the frame may inspect its surfaces: a wireframe, the asset checker, alpha hidden, or the parallax, normal map
// or height debug views. Without it their code is compiled out, which frees registers.
override IS_INSPECTED: bool = true;
// Whether this pipeline draws a terrain's batch (`StaticMaterialType::Terrain`). It compiles only the terrain's
// shading, and every other pipeline compiles that out, so neither pays for the other's registers.
override IS_TERRAIN_DRAW: bool = false;

// The paths below are on by default, so a module built without a permutation (the translucency, the glass) keeps them
// all. A batch's pipeline compiles out the ones none of its surfaces can take (`StaticDrawPermutation::with_batch`).
//
// Height march, the steep parallax or the parallax occlusion: only for a parallax batch
// (`StaticMaterialType::Parallax`).
override HAS_PARALLAX: bool = true;
// Foliage lighting on a swaying tree's cut-out branches (`vs_tree`'s flora): only for a tree's cut-out batches.
override HAS_FOLIAGE: bool = true;
// Hemisphere lightmap (`SURFACE_HAS_HEMI`): for every batch but a spawned model's, which its place's cube lights.
override HAS_HEMI: bool = true;
// Self-lit fill: only a scripted shader gives a surface emission, never a terrain's or a parallax surface's described
// blender.
override HAS_EMISSION: bool = true;

// Untextured grey of a wireframe's edges, lit as a surface is.
const WIRE_COLOR: vec3<f32> = vec3<f32>(0.75);

// Sky share of an object under open sky, `ps_r2_dhemi_sky_scale`, used where no estimate exists.
const OPEN_SKY: f32 = 0.08;

struct GBufferVarying {
  // Invariant, so a cut-out's depth-only draw and its shading draw produce exactly the same depth.
  @builtin(position) @invariant clip: vec4<f32>,
  @location(0) normal: vec3<f32>,
  @location(1) tangent: vec3<f32>,
  @location(2) binormal: vec3<f32>,
  @location(3) uv: vec2<f32>,
  @location(4) lightmap_uv: vec2<f32>,
  @location(5) hemi: f32,
  @location(6) @interpolate(flat) surface: u32,
  // Cluster and place drawn, for a pick to read back.
  @location(7) @interpolate(flat) entry: vec2<u32>,
  // Sky share of a spawned object, `hemi_value`, which lights a forward-drawn model.
  @location(8) @interpolate(flat) sky: f32,
  // Per-vertex light of a forward-drawn model, as the engine computes it.
  @location(9) light: vec3<f32>,
  // One-hot corner of the vertex in its triangle, from which a wireframe finds the edges.
  @location(10) barycentric: vec3<f32>,
  // World position, and the offset to the previous frame's, for the motion.
  @location(11) world: vec3<f32>,
  @location(12) moved: vec3<f32>,
  // Whether a tree's leaves are lit as foliage, the wetness, which strengthens their normal map's tilt, and whether
  // these are leaves at all, whatever wind moves them.
  @location(13) @interpolate(flat) flora: vec3<f32>,
  // How many metres one repeat of the base coordinate spans across the triangle: it measures a relief's depth for its
  // motion and holds a parallax surface's to `RELIEF_DEEPEST`. Nought where it is not measured. One value a triangle,
  // yet not flat: the flat values leave one component free, which D3D12 packs `static/triangle_ids`' primitive index
  // into, and taken here, its stages no longer link.
  @location(14) repeat_extent: f32,
};

struct GBufferOutput {
  // Albedo, then gloss.
  @location(0) albedo: vec4<f32>,
  // View-space normal, octahedral.
  @location(1) normal: vec2<f32>,
  // Hemisphere, sun, material slice, then the flags (`encode_gbuffer_flags`).
  @location(2) material: vec4<f32>,
  // Screen motion since the last frame of the point shown, a relief's included, as `camera_motion` measures it.
  @location(3) motion: vec2<f32>,
  // Depth of the surface below its relief's top where the parallax occlusion marches it, then 1 minus the shallowest
  // water whose reflection clears the relief (`ViewTargets::RELIEF`).
  @location(4) relief: vec2<f32>,
};

// Returns whether a place is first person: its transform is from the eye's space, and it draws through the first-person
// lens.
fn is_first_person(place: Place) -> bool {
  return (place.skin.w & PLACE_FIRST_PERSON) != 0u;
}

// Places a vertex in the world, swayed by the wind by its rigidity, or by the flow-field motion by its `foliage` kind
// and texture `v`. A sector's geometry does not sway.
//
// A first-person vertex is placed in the eye's space, then moved to where the camera's lens shows it as the
// first-person lens would, in front of everything.
fn place_vertex(pulled: PulledVertex, position: vec3<f32>, normal: vec4<f32>, tangent: vec4<f32>, binormal: vec4<f32>,
  rigidity: f32, foliage: vec2<f32>) -> GBufferVarying {
  let place: Place = pulled.place;
  let matrix: mat4x4<f32> = place.transform;
  let placed: vec3<f32> = (matrix * vec4<f32>(position, 1.0)).xyz;
  let is_eye_space: bool = is_first_person(place);
  var world: vec4<f32> = vec4<f32>(swayed(placed, place.transform[3].y, rigidity, foliage), 1.0);
  let linear: mat3x3<f32> = mat3x3<f32>(place.transform[0].xyz, place.transform[1].xyz, place.transform[2].xyz);
  // Inverse transpose of a matrix without shear: each axis divided by its squared length.
  let scale: vec3<f32> = vec3<f32>(dot(place.transform[0].xyz, place.transform[0].xyz), dot(place.transform[1].xyz, place.transform[1].xyz),
    dot(place.transform[2].xyz, place.transform[2].xyz));
  // A first-person place's directions are already in the eye's space, as the G-buffer's normals are.
  var view: mat3x3<f32> = mat3x3<f32>(camera.view[0].xyz, camera.view[1].xyz, camera.view[2].xyz);
  var out: GBufferVarying;

  if (is_eye_space) {
    world = vec4<f32>(camera_first_person_world(placed, camera.view), 1.0);
    view = mat3x3<f32>(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0, 0.0, 1.0));
  }

  out.clip = camera.view_projection * world;

  if (is_eye_space) {
    out.clip = camera_first_person_clip(out.clip);
  }

  out.normal = normalize(view * (linear * (unpack_direction(normal) / scale)));
  out.tangent = view * (linear * unpack_direction(tangent));
  out.binormal = view * (linear * unpack_direction(binormal));
  out.hemi = normal.w * place.info.x + place.info.y;
  out.surface = pulled.surface;
  out.entry = pulled.entry;
  out.sky = OPEN_SKY;
  out.light = vec3<f32>(0.0);
  out.barycentric = vec3<f32>(0.0);
  out.world = world.xyz;
  out.flora = vec3<f32>(0.0);
  out.repeat_extent = 0.0;
  out.moved = swayed_before(placed, place.transform[3].y, rigidity, foliage) - world.xyz;

  // A script declaring no shadow element leaves the surface out of every shadow map (`_lua_Compile`'s `E[2]`).
  if (IS_SHADOW_DRAW && (surfaces[pulled.surface].flags & SURFACE_IS_SHADOWLESS) != 0u) {
    out.clip = vec4<f32>(0.0);
  }

  return out;
}

@vertex
fn vs_baked(@builtin(vertex_index) vertex_index: u32, @builtin(instance_index) instance_index: u32) -> GBufferVarying {
  let pulled: PulledVertex = pull(vertex_index, instance_index);
  var out: GBufferVarying = baked_vertex(pulled, vertex_index);

  if ((HAS_PARALLAX || IS_TERRAIN_DRAW) && !IS_SHADOW_DRAW) {
    out.repeat_extent = baked_repeat_extent(pull_triangle(vertex_index, instance_index), pulled.place.transform);
  }

  return out;
}

// How many metres one repeat of the base coordinate spans across a baked triangle placed by `transform`, its corners at
// `corners`: the root of its area over its coordinate's, nought where the coordinate spans none.
fn baked_repeat_extent(corners: vec3<u32>, transform: mat4x4<f32>) -> f32 {
  let first: vec3<f32> = static_position(corners.x);
  let across: vec3<f32> = (transform * vec4<f32>(static_position(corners.y) - first, 0.0)).xyz;
  let down: vec3<f32> = (transform * vec4<f32>(static_position(corners.z) - first, 0.0)).xyz;
  let first_uv: vec2<f32> = corner_uv(corners.x);
  let across_uv: vec2<f32> = corner_uv(corners.y) - first_uv;
  let down_uv: vec2<f32> = corner_uv(corners.z) - first_uv;
  let coordinate_area: f32 = abs(across_uv.x * down_uv.y - across_uv.y * down_uv.x);

  return select(0.0, sqrt(length(cross(across, down)) / max(coordinate_area, 1e-12)), coordinate_area > 1e-12);
}

// A baked vertex's base coordinate by its first word alone.
fn corner_uv(at: u32) -> vec2<f32> {
  return baked_uv(words[at + VERTEX_UV], unpack4x8unorm(words[at + VERTEX_TANGENT]),
    unpack4x8unorm(words[at + VERTEX_BINORMAL]));
}

// Returns the vertex of a sector or an instanced mesh, with base and lightmap coordinates of the baked layout.
fn baked_vertex(pulled: PulledVertex, vertex_index: u32) -> GBufferVarying {
  let at: u32 = pulled.word;
  let binormal: vec4<f32> = unpack4x8unorm(words[at + VERTEX_BINORMAL]);
  let tangent: vec4<f32> = unpack4x8unorm(words[at + VERTEX_TANGENT]);
  let position: vec3<f32> = static_position(at);
  var out: GBufferVarying = place_vertex(pulled, position, unpack4x8unorm(words[at + VERTEX_NORMAL]), tangent, binormal,
    0.0, vec2<f32>(FOLIAGE_NONE, 0.0));

  out.uv = baked_uv(words[at + VERTEX_UV], tangent, binormal);
  out.lightmap_uv = baked_lightmap_uv(words[at + VERTEX_EXTRA]);
  out.barycentric = corner_barycentric(vertex_index);

  return out;
}

@vertex
fn vs_tree(@builtin(vertex_index) vertex_index: u32, @builtin(instance_index) instance_index: u32) -> GBufferVarying {
  let pulled: PulledVertex = pull(vertex_index, instance_index);
  let at: u32 = pulled.word;
  let position: vec3<f32> = static_position(at);
  // Rigidity is in the second coordinate pair, scaled as `consts.x` does. An object stored as a tree stands still, as
  // `tree_s` draws it.
  let is_still: bool = (surfaces[pulled.surface].flags & SURFACE_NO_WIND) != 0u;
  let rigidity: f32 = select(unpack_shorts(words[at + VERTEX_EXTRA]).x / 2048.0, 0.0, is_still);
  let uv: vec2<f32> = unpack_shorts(words[at + VERTEX_UV]) / 2048.0;
  // The flow-field motion swings a trunk and tosses a cut-out branch or leaf, as `tree_branch` does.
  let is_branch: bool = (surfaces[pulled.surface].flags & SURFACE_IS_CUT_OUT) != 0u;
  let kind: f32 = tree_foliage_kind(is_still, is_branch);
  var out: GBufferVarying = place_vertex(pulled, position, unpack4x8unorm(words[at + VERTEX_NORMAL]),
    unpack4x8unorm(words[at + VERTEX_TANGENT]), unpack4x8unorm(words[at + VERTEX_BINORMAL]), rigidity,
    vec2<f32>(kind, uv.y));

  // Cut-out branches of a swaying tree are leaves under either wind. A tree that stands still is another model stored
  // as one, such as a vehicle or a wreck.
  out.flora.z = select(0.0, 1.0, kind == FOLIAGE_BRANCH);

  // Under the flow-field motion a crown is lit as a sphere about its foot instead of by its cards, with at least 0.3 of
  // the sky.
  if (kind == FOLIAGE_BRANCH && is_flow_field_foliage(wind, vec2<f32>(kind, uv.y))) {
    let place: Place = pulled.place;
    let linear: mat3x3<f32> = mat3x3<f32>(place.transform[0].xyz, place.transform[1].xyz, place.transform[2].xyz);
    let view: mat3x3<f32> = mat3x3<f32>(camera.view[0].xyz, camera.view[1].xyz, camera.view[2].xyz);
    let n: vec3<f32> = normalize(position + vec3<f32>(0.0, 1e-4, 0.0));
    let axis: vec3<f32> = select(vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(0.0, 1.0, 0.0), abs(n.z) > 0.99);
    let t: vec3<f32> = normalize(cross(n, axis));

    out.normal = normalize(view * (linear * n));
    out.tangent = view * (linear * t);
    out.binormal = view * (linear * normalize(cross(n, t)));
    out.hemi = clamp(out.hemi, 0.3, 1.0);

    if (wind.foliage_flora.w > 0.5) {
      out.flora = vec3<f32>(1.0, wind.foliage_flora.z, 1.0);
    }
  }

  out.uv = uv;
  out.lightmap_uv = vec2<f32>(0.0);
  out.barycentric = corner_barycentric(vertex_index);

  return out;
}

// Pulls a spawned model's vertex: unswayed, its base coordinate two floats, without a lightmap. Its hemisphere comes
// from its place's cube along the normal where the level's lighting was estimated for it.
@vertex
fn vs_model(@builtin(vertex_index) vertex_index: u32, @builtin(instance_index) instance_index: u32) -> GBufferVarying {
  var out: GBufferVarying = model_vertex(pull(vertex_index, instance_index));

  out.barycentric = corner_barycentric(vertex_index);

  return out;
}

// Returns the one-hot corner of a pulled vertex; a cluster's vertices run three a triangle.
fn corner_barycentric(vertex_index: u32) -> vec3<f32> {
  let corner: u32 = vertex_index % 3u;

  return vec3<f32>(f32(corner == 0u), f32(corner == 1u), f32(corner == 2u));
}

// Returns whether a wireframe drops a fragment: one more than a pixel from its triangle's edges. The derivatives are
// taken before any branch.
fn is_off_wire(in: GBufferVarying) -> bool {
  let width: vec3<f32> = max(fwidth(in.barycentric), vec3<f32>(1e-6));
  let reach: vec3<f32> = in.barycentric / width;

  return IS_INSPECTED && camera.modes.x > 0.5 && min(reach.x, min(reach.y, reach.z)) > 1.0;
}

// Returns a surface as a wireframe draws it: one untextured grey, with the surface's own light.
fn wired(shaded: GBufferOutput) -> GBufferOutput {
  var out: GBufferOutput = shaded;

  if (IS_INSPECTED && camera.modes.x > 0.5) {
    out.albedo = vec4<f32>(WIRE_COLOR, DEFAULT_GLOSS);
  }

  return out;
}

// Returns the vertex position stored at word `at` of the arena.
fn static_position(at: u32) -> vec3<f32> {
  return vertex_position(words[at + VERTEX_POSITION], words[at + VERTEX_POSITION + 1u], words[at + VERTEX_POSITION + 2u]);
}

// Returns a spawned model's vertex in its object's place, unswayed.
fn model_position(pulled: PulledVertex) -> vec3<f32> {
  return static_position(pulled.word);
}

// Model's vertex moved by its bones, in this frame or the last: each linked bone's matrix applied by weight.
struct SkinnedVertex {
  position: vec3<f32>,
  normal: vec4<f32>,
  tangent: vec4<f32>,
  binormal: vec4<f32>,
};

// Applies one bone's row-major 3x4 matrix to a point, or to a direction where `w` is 0.
fn apply_bone(first: u32, point: vec4<f32>) -> vec3<f32> {
  return vec3<f32>(dot(bones[first], point), dot(bones[first + 1u], point), dot(bones[first + 2u], point));
}

// Turns a direction packed as a `D3DCOLOR` by the bones and packs it again, keeping its fourth byte.
fn skin_direction(packed: vec4<f32>, ids: vec4<u32>, weights: vec4<f32>, base: u32) -> vec4<f32> {
  let direction: vec4<f32> = vec4<f32>(unpack_direction(packed), 0.0);
  var turned: vec3<f32> = vec3<f32>(0.0);

  for (var link: u32 = 0u; link < 4u; link++) {
    turned += apply_bone(base + ids[link] * 3u, direction) * weights[link];
  }

  let unit: vec3<f32> = normalize(turned + vec3<f32>(0.0, 0.0, 1e-6));

  return vec4<f32>(unit.zyx * 0.5 + 0.5, packed.w);
}

// Returns a model's vertex moved by its place's bones, with last frame's matrices where `is_previous`. A rigid model,
// or a vertex linked to no bone, stays as stored.
fn skin_vertex(pulled: PulledVertex, is_previous: bool) -> SkinnedVertex {
  let at: u32 = pulled.word;
  let stored: SkinnedVertex = SkinnedVertex(model_position(pulled), unpack4x8unorm(words[at + VERTEX_NORMAL]),
    unpack4x8unorm(words[at + VERTEX_TANGENT]), unpack4x8unorm(words[at + VERTEX_BINORMAL]));
  let skin: vec4<u32> = pulled.place.skin;
  let bone_count: u32 = skin.w & PLACE_BONES;

  if (bone_count == 0u) {
    return stored;
  }

  let link: u32 = (skin.y + at / 8u - skin.z) * 2u;
  let packed_ids: u32 = skins[link];
  let ids: vec4<u32> = vec4<u32>(packed_ids & 255u, (packed_ids >> 8u) & 255u, (packed_ids >> 16u) & 255u,
    packed_ids >> 24u);
  let raw: vec4<f32> = unpack4x8unorm(skins[link + 1u]);
  let total: f32 = raw.x + raw.y + raw.z + raw.w;

  if (total <= 0.0) {
    return stored;
  }

  let weights: vec4<f32> = raw / total;
  // Last frame's matrices follow this frame's, in the same number.
  let base: u32 = skin.x + select(0u, bone_count * 3u, is_previous);
  var position: vec3<f32> = vec3<f32>(0.0);

  for (var index: u32 = 0u; index < 4u; index++) {
    position += apply_bone(base + ids[index] * 3u, vec4<f32>(stored.position, 1.0)) * weights[index];
  }

  return SkinnedVertex(position, skin_direction(stored.normal, ids, weights, base),
    skin_direction(stored.tangent, ids, weights, base), skin_direction(stored.binormal, ids, weights, base));
}

fn model_vertex(pulled: PulledVertex) -> GBufferVarying {
  let skinned: SkinnedVertex = skin_vertex(pulled, false);
  var out: GBufferVarying = place_vertex(pulled, skinned.position, skinned.normal, skinned.tangent,
    skinned.binormal, 0.0, vec2<f32>(FOLIAGE_NONE, 0.0));
  let place: Place = pulled.place;
  let at: u32 = pulled.word;
  let normal: vec4<f32> = skinned.normal;

  let bone_count: u32 = place.skin.w & PLACE_BONES;
  let is_movable: bool = (place.skin.w & PLACE_MOVABLE) != 0u;

  if (bone_count != 0u || is_movable) {
    // Position from last frame's bones, for the motion.
    var before: vec3<f32> = skinned.position;

    if (bone_count != 0u) {
      before = skin_vertex(pulled, true).position;
    }

    // A movable place applies last frame's transform, which follows its bones' matrices.
    var previous: vec3<f32> = (place.transform * vec4<f32>(before, 1.0)).xyz;

    if (is_movable) {
      previous = apply_bone(place.skin.x + bone_count * 6u, vec4<f32>(before, 1.0));
    }

    // A first-person place was in the eye's space then too, so last frame's camera takes it to the world.
    if (is_first_person(place)) {
      previous = camera_first_person_world(previous, camera.view_previous);
    }

    out.moved = previous - out.world;
  }

  out.uv = vec2<f32>(bitcast<f32>(words[at + VERTEX_UV]), bitcast<f32>(words[at + VERTEX_EXTRA]));
  out.lightmap_uv = vec2<f32>(0.0);

  if (place.cube.w != 0u) {
    var linear: mat3x3<f32> = mat3x3<f32>(place.transform[0].xyz, place.transform[1].xyz, place.transform[2].xyz);

    // The cube's faces are in world space, so a first-person place's directions are turned back from the eye's.
    if (is_first_person(place)) {
      linear = transpose(mat3x3<f32>(camera.view[0].xyz, camera.view[1].xyz, camera.view[2].xyz)) * linear;
    }

    out.hemi = cube_hemi(place.cube, normalize(linear * unpack_direction(normal)));
    out.sky = bitcast<f32>(place.cube.z);
  }

  return out;
}

// Texture coordinates and their derivatives, taken where control flow is uniform, since textures are sampled under a
// surface's own flags, where implicit derivatives are not allowed.
struct Footprint {
  uv: vec2<f32>,
  // Base coordinate before any parallax, from which the parallax view measures the shift.
  origin: vec2<f32>,
  // Results of the parallax occlusion on a steep surface: how far low ground darkens, the share of sun that reaches the
  // point, its depth below the relief's top, the shallowest water whose reflection clears the relief, the metres the
  // point lies below the drawn surface, and whether it marched. Without a march they are 0, 1, 0, 1, 0 and false.
  cavity: f32,
  relief: f32,
  sink: f32,
  clearance: f32,
  displacement: f32,
  is_relief: bool,
  dx: vec2<f32>,
  dy: vec2<f32>,
  lightmap: vec2<f32>,
  lightmap_dx: vec2<f32>,
  lightmap_dy: vec2<f32>,
};

fn take_footprint(in: GBufferVarying) -> Footprint {
  let uv: vec2<f32> = in.uv * surfaces[in.surface].tiling;
  let scale: f32 = texture_footprint_scale();

  return Footprint(uv, uv, 0.0, 1.0, 0.0, 1.0, 0.0, false, dpdx(uv) * scale, dpdy(uv) * scale, in.lightmap_uv,
    dpdx(in.lightmap_uv), dpdy(in.lightmap_uv));
}

// The engines' steep parallax (`UpdateTC` under `USE_STEEPPARALLAX`). Within `STEEP_FADE.y` metres it marches the base
// coordinate along the eye's lean in tangent space, over the height in the normal correction's alpha. `STEEP_STEPS`
// runs from grazing to head on. The result is interpolated between the last two steps and fades out over `STEEP_FADE`.
const STEEP_FADE: vec2<f32> = vec2<f32>(8.0, 12.0);
const STEEP_STEPS: vec2<f32> = vec2<f32>(25.0, 5.0);
// `fParallaxOffset * 1.2`: farthest the march moves the coordinate.
const STEEP_REACH: f32 = -0.0156;

// Coordinate offset of a marched terrain, its layers weighed as they blend, as a share of the march's reach, for the
// parallax view. It is set only where the parallax occlusion marched.
var<private> terrain_moved: vec2<f32> = vec2<f32>(0.0);
var<private> is_terrain_marched: bool = false;

// Depth, as a share of the relief, at which an occlusion march places a surface the engines leave flat. At the middle,
// a height that stays near a half leaves the coordinate in place.
const OCCLUSION_PLANE: f32 = 0.5;

// Smallest mean alpha of a normal correction that holds a height. One made without a height is black, which a march
// would read as the deepest hollow everywhere.
const RELIEF_LEAST_MEAN: f32 = 2.0 / 255.0;

// Deepest relief of a marched surface in metres, from a white height to a black one. Its depth is a share of its
// coordinate, so a texture spanning a whole building's side would otherwise sink metres. Most heights use a third of
// that range, so a lower cap flattens ordinary walls, whose textures span some nine metres.
const RELIEF_DEEPEST: f32 = 0.2;

// Returns whether the parallax occlusion marches a surface the engines leave flat (`SURFACE_HAS_PARALLAX_OCCLUSION`).
fn has_parallax_occlusion(flags: u32) -> bool {
  return has_surfaces_bit(SURFACES_STEEP) && has_surfaces_bit(SURFACES_PARALLAX_OCCLUSION) &&
    (flags & SURFACE_HAS_PARALLAX_OCCLUSION) != 0u;
}

// Returns whether a height channel holds any relief, by its mean, the alpha of the coarsest mip.
fn has_relief_height(slot: u32) -> bool {
  let coarsest: f32 = f32(textureNumLevels(textures[slot]) - 1u);

  return textureSampleLevel(textures[slot], texture_sampler, vec2<f32>(0.5), coarsest).a > RELIEF_LEAST_MEAN;
}

fn steep_footprint(in: GBufferVarying, at: Footprint) -> Footprint {
  // Only a parallax batch's surfaces march; a terrain binds no normal map of its own and is never among them.
  if (!HAS_PARALLAX) {
    return at;
  }

  let surface: Surface = surfaces[in.surface];
  let position: vec3<f32> = (camera.view * vec4<f32>(in.world, 1.0)).xyz;
  let distance: f32 = -position.z;

  if (has_parallax_occlusion(surface.flags) && has_relief_height(surface.textures[SLOT_NORMAL_CORRECTION])) {
    return surface_relief(in, at, position, OCCLUSION_PLANE);
  }

  if (!has_surfaces_bit(SURFACES_STEEP) || (surface.flags & SURFACE_IS_STEEP) == 0u) {
    return at;
  }

  if (has_surfaces_bit(SURFACES_PARALLAX_OCCLUSION)) {
    return surface_relief(in, at, position, 0.0);
  }

  if (distance >= STEEP_FADE.y) {
    return at;
  }

  let to_eye: vec3<f32> = -camera_view_ray(position);
  let eye: vec3<f32> = normalize(vec3<f32>(dot(normalize(in.tangent), to_eye), dot(normalize(in.binormal), to_eye),
    dot(normalize(in.normal), to_eye)));
  let steps: f32 = mix(STEEP_STEPS.x, STEEP_STEPS.y, eye.z);
  let step_size: f32 = 1.0 / steps;
  let reach: vec2<f32> = eye.xy * STEEP_REACH;
  let per_step: vec2<f32> = reach * step_size;
  let slot: u32 = surface.textures[SLOT_NORMAL_CORRECTION];
  var offset: vec2<f32> = at.uv;
  var height: f32 = 0.0;
  var bound: f32 = 1.0;

  for (var step: f32 = 0.0; step < steps; step += 1.0) {
    if (height < bound) {
      offset += per_step;
      height = textureSampleLevel(textures[slot], texture_sampler, offset, 0.0).a;
      bound -= step_size;
    }
  }

  // Interpolate between the last step and the one before it, where the heights cross the bound.
  offset -= per_step;

  let previous: f32 = textureSampleGrad(textures[slot], texture_sampler, offset, at.dx, at.dy).a;
  let before: f32 = bound + step_size - previous;
  let after: f32 = bound - height;
  let amount: f32 = select(bound, (bound * before - (bound + step_size) * after) / (before - after),
    abs(before - after) > 1e-6);
  var out: Footprint = at;

  out.uv = at.uv + reach * ((1.0 - amount) * smoothstep(STEEP_FADE.y, STEEP_FADE.x, distance));

  return out;
}

// Applies the parallax occlusion to a steep surface, instead of the engines' parallax, or to a surface they leave
// flat.
//
// The normal correction's alpha is marched as a terrain's layer is, within `parallax_surface.y` metres. The relief is
// `parallax_surface.x` of the coordinate deep, and `RELIEF_DEEPEST` metres at most. The surface is drawn `plane` below
// the relief's top, and its hollows are darkened and shadowed from the sun.
//
// The heights are smoothed over `parallax_surface.z` of the depth. A height that falls at once is a cliff no texel of
// the picture covers, so a look along it smears its edge into lobes and its grain into fur. Smoothed, it falls as a
// slope the picture lies on, and a wider joint keeps its depth. A narrower hole
// darkens by the depth it lost.
fn surface_relief(in: GBufferVarying, at: Footprint, position: vec3<f32>, plane: f32) -> Footprint {
  let range: f32 = camera.parallax_surface.y;
  let distance: f32 = -position.z;

  if (distance >= range) {
    return at;
  }

  let fade: f32 = relief_fade(range, distance);
  let deepest: f32 = select(camera.parallax_surface.x,
    min(camera.parallax_surface.x, RELIEF_DEEPEST / max(in.repeat_extent, 1e-6)), in.repeat_extent > 0.0);
  let rays: ReliefRays = relief_rays(in, position, deepest * fade);
  let slot: u32 = surfaces[in.surface].textures[SLOT_NORMAL_CORRECTION];
  let seen_lod: f32 = relief_lod(slot, at.dx, at.dy);
  let lod: f32 = max(seen_lod, relief_smooth_lod(slot, deepest * camera.parallax_surface.z));
  let hit: vec3<f32> = relief_march(slot, at.uv, lod, 1.0, rays.reach, rays.steps, 3u, plane);
  let height: f32 = 1.0 - hit.z;
  let pore: f32 = relief_pore(slot, hit, lod, seen_lod, 3u);
  let hollow: f32 = (1.0 - height * height) * RELIEF_CAVITY + pore * RELIEF_PORE_CAVITY;
  var out: Footprint = at;

  out.uv = hit.xy;
  out.cavity = min(hollow * camera.parallax_mix.y * fade, RELIEF_CAVITY_MOST);
  out.sink = hit.z;
  out.clearance = relief_clearance(slot, hit.xy, lod, 1.0, rays.reach, 3u);
  out.displacement = (hit.z - plane) * deepest * fade * in.repeat_extent;
  out.is_relief = true;

  if (rays.is_lit) {
    out.relief = mix(1.0, relief_shadow(slot, hit, lod, 1.0, rays.to_sun, 3u), camera.parallax_light.w);
  }

  return out;
}

// Replaces a surface's albedo with what a surfaces debug view shows, leaving the rest of the shading:
// - parallax: the coordinate's offset as a share of the march's reach, across in red and down in green about a half,
//   over full blue. A surface with parallax that did not march shows a half in both; any other is dim grey;
// - normal maps: the normal in the surface's tangent space, coloured as a normal map, lavender where flat. A surface
//   without a normal map is red;
// - heights: a terrain's detail heights weighed by its mask, or a steep surface's height, from black to white. Any
//   other surface is dim blue;
// - mips: the mip the base texture is read at (`mip_colour`). A surface without a base texture is grey.
//
// Greys, blues, reds and mip colours are shaded by the surface's brightness.
fn surfaces_shown(in: GBufferVarying, at: Footprint, shaded: GBufferOutput) -> GBufferOutput {
  let is_parallax: bool = IS_INSPECTED && has_surfaces_bit(SURFACES_PARALLAX_SHOWN);
  let is_height_maps: bool = IS_INSPECTED && has_surfaces_bit(SURFACES_HEIGHT_MAPS_SHOWN);
  let is_mip: bool = IS_INSPECTED && has_surfaces_bit(SURFACES_MIP_SHOWN);

  if (!is_parallax && !is_height_maps && !is_mip && !(IS_INSPECTED && has_surfaces_bit(SURFACES_NORMAL_MAPS_SHOWN))) {
    return shaded;
  }

  var out: GBufferOutput = shaded;
  let flags: u32 = surfaces[in.surface].flags;
  let brightness: f32 = luminance(shaded.albedo.rgb);

  if (is_mip) {
    var shown: vec3<f32> = vec3<f32>(0.25 + 0.25 * brightness);

    if ((flags & SURFACE_HAS_BASE) != 0u) {
      let size: vec2<f32> = vec2<f32>(textureDimensions(textures[surfaces[in.surface].textures[SLOT_BASE]], 0));
      let texels: f32 = max(length(at.dx * size), length(at.dy * size));

      shown = mip_colour(log2(max(texels, 1e-6))) * (0.6 + 0.4 * brightness);
    }

    out.albedo = vec4<f32>(shown, shaded.albedo.a);

    return out;
  }

  if (is_parallax) {
    let is_steep: bool = (has_surfaces_bit(SURFACES_STEEP) && (flags & SURFACE_IS_STEEP) != 0u) ||
      has_parallax_occlusion(flags);
    // Farthest a march moves the coordinate: the engines' fixed reach, or the occlusion's depth over the grazing bias.
    let reach: f32 = select(abs(STEEP_REACH), max(camera.parallax_surface.x / RELIEF_GRAZING, 1e-4),
      has_surfaces_bit(SURFACES_PARALLAX_OCCLUSION));
    let moved: vec2<f32> = select((at.uv - at.origin) / reach, terrain_moved, is_terrain_marched);

    out.albedo = vec4<f32>(select(vec3<f32>(0.08 + 0.25 * brightness),
      vec3<f32>(clamp(moved, vec2<f32>(-1.0), vec2<f32>(1.0)) * 0.5 + 0.5, 1.0), is_steep || is_terrain_marched),
      shaded.albedo.a);

    return out;
  }

  if (is_height_maps) {
    out.albedo = vec4<f32>(vec3<f32>(0.04, 0.06, 0.14) * (0.5 + brightness), shaded.albedo.a);

    if (IS_TERRAIN_DRAW) {
      let surface: Surface = surfaces[in.surface];
      let mask: vec4<f32> = sample_slot(surface.terrain.mask, at.uv, at.dx, at.dy);
      let weights: vec4<f32> = mask / max(dot(mask, vec4<f32>(1.0)), 1e-4);
      let scale: f32 = surface.detail_scale;
      var height: f32 = 0.0;

      for (var layer: u32 = 0u; layer < 4u; layer++) {
        height += sample_slot(surface.terrain.heights[layer], at.origin * scale, at.dx * scale, at.dy * scale).r *
          weights[layer];
      }

      out.albedo = vec4<f32>(vec3<f32>(height), shaded.albedo.a);
    } else if ((flags & (SURFACE_IS_STEEP | SURFACE_HAS_PARALLAX_OCCLUSION)) != 0u) {
      let height: f32 = sample_slot(surfaces[in.surface].textures[SLOT_NORMAL_CORRECTION], at.uv, at.dx, at.dy).a;

      out.albedo = vec4<f32>(vec3<f32>(height), shaded.albedo.a);
    }

    return out;
  }

  let has_normal_map: bool = IS_TERRAIN_DRAW || (flags & SURFACE_HAS_NORMAL_MAP) != 0u;
  let normal: vec3<f32> = octahedral_decode(shaded.normal);
  let tangent: vec3<f32> = vec3<f32>(dot(normal, normalize(in.tangent)), dot(normal, normalize(in.binormal)),
    dot(normal, normalize(in.normal)));
  let missing: vec3<f32> = vec3<f32>(0.3 + 0.5 * brightness, 0.04, 0.04);

  out.albedo = vec4<f32>(select(missing, tangent * 0.5 + 0.5, has_normal_map), shaded.albedo.a);

  return out;
}

// Samples a slot's texture at `uv`, at the mip the derivatives `dx` and `dy` pick.
fn sample_slot(slot: u32, uv: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> vec4<f32> {
  return textureSampleGrad(textures[slot], texture_sampler, uv, dx, dy);
}

// Returns what a normal map's correction adds to its normal: nothing where the surface names none, whose slot is zero.
fn normal_correction(slot: u32, uv: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> vec3<f32> {
  if (slot == 0u) {
    return vec3<f32>(0.0);
  }

  return sample_slot(slot, uv, dx, dy).xyz - 0.5;
}

// Returns the uv checker an asset viewer draws instead of a surface's textures: white and dark cells, eight a side in
// each repeat.
fn checker_texel(uv: vec2<f32>) -> vec4<f32> {
  let cell: vec2<f32> = floor(uv * camera.modes.y * 8.0);

  return vec4<f32>(vec3<f32>(select(64.0 / 255.0, 1.0, abs((cell.x + cell.y) % 2.0) < 0.5)), 1.0);
}

fn base_texel(in: GBufferVarying, at: Footprint) -> vec4<f32> {
  let surface: Surface = surfaces[in.surface];

  if (IS_INSPECTED && camera.modes.y > 0.0) {
    return checker_texel(in.uv);
  }

  // A terrain always has a base texture, stored beside its mask.
  if (!IS_TERRAIN_DRAW && (surface.flags & SURFACE_HAS_BASE) == 0u) {
    return select(vec4<f32>(1.0), vec4<f32>(camera.plain.rgb, 1.0), camera.plain.w > 0.5);
  }

  return sample_slot(surface.textures[SLOT_BASE], at.uv, at.dx, at.dy);
}

// Terrain layers over the base: the four details, their tangent-space normals at twice the tilt and their gloss,
// weighed by the normalised mask.
//
// `cavity` is how far the parallax occlusion darkens low ground, and `relief` the share of sun that reaches the point;
// 0 and 1 without it.
struct TerrainTexel {
  detail: vec3<f32>,
  normal: vec3<f32>,
  gloss: f32,
  cavity: f32,
  relief: f32,
  // Depth of the blended layers below the relief's top, 0 without a march, and the shallowest water whose reflection
  // clears the relief (`relief_clearance`), 1 without a march.
  sink: f32,
  clearance: f32,
  // Metres the blended layers' points lie below the drawn surface, 0 without a march.
  displacement: f32,
};

// Parallax occlusion of a terrain and of a steep surface, in order:
// - fewest steps of a march, looking straight down;
// - halvings that settle a refined march;
// - darkening of the lowest ground, darkening of a pore the smoothing filled by a whole relief's depth, and the most the
//   two darken together;
// - steps of a shadow ray towards the sun, and its sharpness where it passes under the relief;
// - height band within which a terrain's layers share a texel when they blend by height.
const RELIEF_STEPS_LEAST: f32 = 3.0;
const RELIEF_REFINES: u32 = 3u;
const RELIEF_CAVITY: f32 = 0.125;
const RELIEF_PORE_CAVITY: f32 = 2.0;
const RELIEF_CAVITY_MOST: f32 = 0.6;
const RELIEF_SHADOW_STEPS: u32 = 8u;
const RELIEF_SHADOW_SHARPNESS: f32 = 8.0;
const TERRAIN_BLEND_BAND: f32 = 0.25;

// Depth of a terrain's drawn surface in its relief, as a share of the relief's depth. A half is the heights' mean, so
// hills rise as far as hollows sink and the ground meets a wall's foot where it is drawn.
const TERRAIN_PLANE: f32 = 0.5;

// Detail of one terrain layer, and its normal map's tangent-space normal and gloss.
struct TerrainSample {
  detail: vec3<f32>,
  normal: vec3<f32>,
  gloss: f32,
};

// Terrain layer as the surface shows it: its picture and the share of each hex copy in it. Only the first copy has a
// share without hex tiling.
struct TerrainRead {
  picture: TerrainSample,
  shares: vec3<f32>,
};

// Reads a layer's detail and normal map, either directly at `uv`, as the engines do, or across the three hex copies at
// `base`.
//
// Each copy's normal is turned back to the surface's, and the copies in `shown` are blended by nearness and brightness.
// `uv` is in the copy the march ran in, `base` in the surface's own coordinates, with the march's offset turned back
// from that copy.
fn terrain_sample(
  detail_slot: u32,
  normal_slot: u32,
  is_packed: bool,
  tiles: HexTiles,
  shown: vec3<bool>,
  is_hex_tiled: bool,
  uv: vec2<f32>,
  base: vec2<f32>,
  dx: vec2<f32>,
  dy: vec2<f32>,
) -> TerrainRead {
  if (!is_hex_tiled) {
    return TerrainRead(terrain_layer(detail_slot, normal_slot, is_packed, uv, dx, dy), vec3<f32>(1.0, 0.0, 0.0));
  }

  var first: TerrainSample;
  var second: TerrainSample;
  var third: TerrainSample;

  if (shown.x) {
    first = terrain_copy(detail_slot, normal_slot, is_packed, tiles.first, base, dx, dy);
  }

  if (shown.y) {
    second = terrain_copy(detail_slot, normal_slot, is_packed, tiles.second, base, dx, dy);
  }

  if (shown.z) {
    third = terrain_copy(detail_slot, normal_slot, is_packed, tiles.third, base, dx, dy);
  }

  let weights: vec3<f32> = hex_weights(tiles, shown,
    vec3<f32>(luminance(first.detail), luminance(second.detail), luminance(third.detail)), camera.terrain.z);

  return TerrainRead(
    TerrainSample(
      first.detail * weights.x + second.detail * weights.y + third.detail * weights.z,
      first.normal * weights.x + second.normal * weights.y + third.normal * weights.z,
      first.gloss * weights.x + second.gloss * weights.y + third.gloss * weights.z,
    ),
    weights,
  );
}

// Returns a layer's height at `base`, blending the three hex copies by the shares the picture shows. The nearest copy
// alone would break the water and the hollows' shade at each hexagon's edge.
fn terrain_height(slot: u32, tiles: HexTiles, shares: vec3<f32>, base: vec2<f32>, lod: f32) -> f32 {
  var height: f32 = 0.0;

  // A copy not read for the picture (`hex_shown`) has no share here either.
  for (var index: u32 = 0u; index < 3u; index++) {
    if (shares[index] > 0.0) {
      height += textureSampleLevel(textures[slot], texture_sampler, hex_at(hex_copy(tiles, index), base), lod).r *
        shares[index];
    }
  }

  return height;
}

// Reads a layer's detail and normal map at `uv`.
fn terrain_layer(
  detail_slot: u32,
  normal_slot: u32,
  is_packed: bool,
  uv: vec2<f32>,
  dx: vec2<f32>,
  dy: vec2<f32>,
) -> TerrainSample {
  let texel: vec4<f32> = sample_slot(normal_slot, uv, dx, dy);

  return TerrainSample(
    sample_slot(detail_slot, uv, dx, dy).rgb,
    unpack_normal(texel, is_packed),
    select(DEFAULT_GLOSS, texel.x, is_packed),
  );
}

// Reads one hex copy of a layer's detail and normal map, along the copy's rotation, and turns its normal back.
fn terrain_copy(
  detail_slot: u32,
  normal_slot: u32,
  is_packed: bool,
  copy: HexCopy,
  base: vec2<f32>,
  dx: vec2<f32>,
  dy: vec2<f32>,
) -> TerrainSample {
  let read: TerrainSample = terrain_layer(detail_slot, normal_slot, is_packed, hex_at(copy, base), hex_along(copy, dx),
    hex_along(copy, dy));

  return TerrainSample(read.detail, vec3<f32>(hex_back(copy, read.normal.xy), read.normal.z), read.gloss);
}

// Rays a relief is marched and shadowed along.
//
// `reach` is the move of the coordinate from the relief's top to its deepest point, and `steps` the march's steps, more
// at a grazing look. `to_sun` is the coordinate's move towards the sun per unit of depth risen, and `is_lit` whether the
// sun stands over the surface to shadow it.
struct ReliefRays {
  reach: vec2<f32>,
  steps: f32,
  to_sun: vec2<f32>,
  is_lit: bool,
};

// Returns the rays into a surface's relief, `depth` of its coordinate deep.
fn relief_rays(in: GBufferVarying, position: vec3<f32>, depth: f32) -> ReliefRays {
  let tangent: vec3<f32> = normalize(in.tangent);
  let binormal: vec3<f32> = normalize(in.binormal);
  let normal: vec3<f32> = normalize(in.normal);
  let eye: vec3<f32> = relief_eye(tangent, binormal, normal, -camera_view_ray(position));
  let sun: vec3<f32> = camera.parallax_light.xyz;
  let light: vec3<f32> = vec3<f32>(dot(tangent, sun), dot(binormal, sun), dot(normal, sun));

  return ReliefRays(
    relief_slope(eye) * depth,
    mix(camera.parallax.x, RELIEF_STEPS_LEAST, saturate(abs(eye.z))),
    light.xy / (light.z + RELIEF_GRAZING) * depth,
    light.z > 0.0 && camera.parallax_light.w > 0.0,
  );
}

// Returns the offset in the world from where the drawn surface shows a relief's point now to where it showed it in the
// last frame. The point lies `displacement` metres below the surface.
fn relief_moved(in: GBufferVarying, displacement: f32) -> vec3<f32> {
  if (displacement == 0.0) {
    return vec3<f32>(0.0);
  }

  let view: mat3x3<f32> = mat3x3<f32>(camera.view[0].xyz, camera.view[1].xyz, camera.view[2].xyz);
  let view_before: mat3x3<f32> = mat3x3<f32>(camera.view_previous[0].xyz, camera.view_previous[1].xyz,
    camera.view_previous[2].xyz);
  let position: vec3<f32> = (camera.view * vec4<f32>(in.world, 1.0)).xyz;
  let position_before: vec3<f32> = (camera.view_previous * vec4<f32>(in.world + in.moved, 1.0)).xyz;
  // The last frame's look turned into this frame's view, the space of the surface's axes.
  let ray_before: vec3<f32> = view * (transpose(view_before) * camera_view_ray(position_before));

  return transpose(view) * relief_slide(normalize(in.tangent), normalize(in.binormal), normalize(in.normal),
    -camera_view_ray(position), -ray_before, displacement);
}

// Returns a relief's depth at a coordinate, 0 at its top, from the height in `channel`. It is scaled by `weight`, so a
// terrain layer of little weight is nearly flat.
fn relief_depth(slot: u32, uv: vec2<f32>, lod: f32, weight: f32, channel: u32) -> f32 {
  return (1.0 - textureSampleLevel(textures[slot], texture_sampler, uv, lod)[channel]) * weight;
}

// Returns the mip a height is read at for a footprint, as trilinear sampling would choose it, so a distant march reads
// what the eye sees there.
fn relief_lod(slot: u32, dx: vec2<f32>, dy: vec2<f32>) -> f32 {
  let size: vec2<f32> = vec2<f32>(textureDimensions(textures[slot]));
  let extent: f32 = max(dot(dx * size, dx * size), dot(dy * size, dy * size));

  return max(0.5 * log2(max(extent, 1e-8)), 0.0);
}

// Returns the mip level that smooths a height over `width` of its coordinate, one texel spanning at least that width.
// It is a whole level, as a level between two reads both at each of a march's reads.
fn relief_smooth_lod(slot: u32, width: f32) -> f32 {
  let size: vec2<f32> = vec2<f32>(textureDimensions(textures[slot]));

  return ceil(log2(max(width * max(size.x, size.y), 1.0)));
}

// Returns how deep a hole that smoothing filled lies under a march's `hit`, its coordinate and depth, found at `lod`.
//
// It reads once at `seen_lod`, the level the eye sees there, and returns 0 where the march read that level itself. It
// darkens the hole rather than moving its coordinate, which would smear the edges the smoothing mends.
fn relief_pore(slot: u32, hit: vec3<f32>, lod: f32, seen_lod: f32, channel: u32) -> f32 {
  if (lod <= seen_lod) {
    return 0.0;
  }

  return max(relief_depth(slot, hit.xy, seen_lod, 1.0, channel) - hit.z, 0.0);
}

// Marches a view ray into a relief and returns the coordinate and the depth where it hits.
//
// The surface is drawn at depth `plane`, so the ray enters the top at `uv - reach * plane`. `reach` is the coordinate's
// move from the top to the deepest point. The last of `steps` is bisected `RELIEF_REFINES` times where refining is on.
// The hit is then interpolated between that step's ends, as bisecting alone shows as ribs across the relief's slopes.
fn relief_march(
  slot: u32,
  uv: vec2<f32>,
  lod: f32,
  weight: f32,
  reach: vec2<f32>,
  steps: f32,
  channel: u32,
  plane: f32,
) -> vec3<f32> {
  let count: u32 = u32(ceil(steps));
  let step: f32 = 1.0 / f32(count);
  let entry: vec2<f32> = uv - reach * plane;
  var depth: f32 = 0.0;
  var surface: f32 = relief_depth(slot, entry, lod, weight, channel);
  var before_depth: f32 = 0.0;
  var before_surface: f32 = surface;

  for (var index: u32 = 0u; index < count; index++) {
    if (surface <= depth) {
      break;
    }

    before_depth = depth;
    before_surface = surface;
    depth += step;
    surface = relief_depth(slot, entry + reach * depth, lod, weight, channel);
  }

  if (camera.parallax.w > 0.5) {
    for (var index: u32 = 0u; index < RELIEF_REFINES; index++) {
      let middle: f32 = (before_depth + depth) * 0.5;
      let middle_surface: f32 = relief_depth(slot, entry + reach * middle, lod, weight, channel);

      if (middle_surface <= middle) {
        depth = middle;
        surface = middle_surface;
      } else {
        before_depth = middle;
        before_surface = middle_surface;
      }
    }
  }

  let above: f32 = before_surface - before_depth;
  let below: f32 = surface - depth;
  let hit: f32 = select(depth, mix(before_depth, depth, above / (above - below)), above - below > 1e-6);

  return vec3<f32>(entry + reach * hit, hit);
}

// Returns the shallowest water over a relief's point at `uv` whose reflection passes over the relief instead of hitting
// a hollow's far side.
//
// It is the least, over the steps of a ray rising one unit of depth, of the relief's depth there plus the rise. `to` is
// the coordinate's move for one unit risen. On a flat relief the reflected ray mirrors the view's march, so `to` is the
// march's `reach`. Deeper water mirrors the sky, shallower the hollow's side.
fn relief_clearance(slot: u32, uv: vec2<f32>, lod: f32, weight: f32, to: vec2<f32>, channel: u32) -> f32 {
  var clearance: f32 = 1.0;

  for (var index: u32 = 1u; index <= RELIEF_SHADOW_STEPS; index++) {
    let rise: f32 = f32(index) / f32(RELIEF_SHADOW_STEPS);

    clearance = min(clearance, relief_depth(slot, uv + to * rise, lod, weight, channel) + rise);
  }

  return clearance;
}

// Returns the share of sun reaching a relief's point `hit`, its coordinate and depth.
//
// A ray rises from the point along `to_sun`, the coordinate's move for one unit of depth. It is shadowed softly where
// it passes under the relief, more strongly near the point.
fn relief_shadow(slot: u32, hit: vec3<f32>, lod: f32, weight: f32, to_sun: vec2<f32>, channel: u32) -> f32 {
  var shadow: f32 = 0.0;

  for (var index: u32 = 1u; index <= RELIEF_SHADOW_STEPS; index++) {
    let along: f32 = f32(index) / f32(RELIEF_SHADOW_STEPS);
    let ray: f32 = hit.z * (1.0 - along);
    let surface: f32 = relief_depth(slot, hit.xy + to_sun * (hit.z * along), lod, weight, channel);

    shadow = max(shadow, (ray - surface) * RELIEF_SHADOW_SHARPNESS * (1.0 - along));
  }

  return 1.0 - saturate(shadow);
}

fn terrain_texel(
  in: GBufferVarying,
  surface: Surface,
  at: Footprint,
  uv: vec2<f32>,
  dx: vec2<f32>,
  dy: vec2<f32>,
) -> TerrainTexel {
  let mask: vec4<f32> = sample_slot(surface.terrain.mask, at.uv, at.dx, at.dy);
  let weights: vec4<f32> = mask / max(dot(mask, vec4<f32>(1.0)), 1e-4);
  var out: TerrainTexel = TerrainTexel(vec3<f32>(0.0), vec3<f32>(0.0), 0.0, 0.0, 1.0, 0.0, 1.0, 0.0);
  let position: vec3<f32> = (camera.view * vec4<f32>(in.world, 1.0)).xyz;
  let range: f32 = camera.parallax.y;
  let is_marched: bool = has_surfaces_bit(SURFACES_PARALLAX_OCCLUSION) && -position.z < range;
  var rays: ReliefRays = ReliefRays(vec2<f32>(0.0), 0.0, vec2<f32>(0.0), false);
  var fade: f32 = 0.0;

  // The depth fades out over the end of the range.
  if (is_marched) {
    fade = relief_fade(range, -position.z);
    rays = relief_rays(in, position, camera.parallax.z * fade);
  }

  // With hex tiling (scale, rotation and sharpness in `camera.terrain`), the march runs in the copy nearest the
  // coordinate, which shows alone across most of its hexagon, so the relief matches the picture. Otherwise it runs in
  // the one unmoved copy.
  let is_hex_tiled: bool = has_surfaces_bit(SURFACES_TERRAIN_HEX_TILED);
  var tiles: HexTiles;
  var nearest: HexCopy = hex_unmoved();
  // Copies every layer reads. One whose share is under half an 8-bit step is skipped, which is two of three across most
  // of a hexagon.
  var shown: vec3<bool> = vec3<bool>(true, false, false);

  if (is_hex_tiled) {
    tiles = hex_tiles(uv, camera.terrain.x, camera.terrain.y);
    nearest = hex_copy(tiles, hex_nearest(tiles));
    shown = hex_shown(tiles, camera.terrain.z);
  }

  let start: vec2<f32> = hex_at(nearest, uv);

  rays.reach = hex_along(nearest, rays.reach);
  rays.to_sun = hex_along(nearest, rays.to_sun);

  // Each layer's hit in that copy, its height there and its depth below the drawn surface as a share of the relief's,
  // or the unmarched coordinate, a half and 0. The dominant layer's values are kept separately, so no array is indexed
  // by a layer known only per pixel.
  var coords: array<vec2<f32>, 4> = array<vec2<f32>, 4>(start, start, start, start);
  var heights: vec4<f32> = vec4<f32>(0.5);
  var displacements: vec4<f32> = vec4<f32>(0.0);
  var lods: vec4<f32> = vec4<f32>(0.0);
  var dominant: u32 = 0u;
  var dominant_coord: vec2<f32> = start;
  var dominant_depth: f32 = 0.0;
  var dominant_lod: f32 = 0.0;

  for (var layer: u32 = 0u; layer < 4u; layer++) {
    let weight: f32 = weights[layer];

    if (weight <= TERRAIN_LAYER_LEAST) {
      continue;
    }

    if (weight > weights[dominant]) {
      dominant = layer;
    }

    if (is_marched) {
      let slot: u32 = surface.terrain.heights[layer];
      let lod: f32 = relief_lod(slot, dx, dy);
      let hit: vec3<f32> = relief_march(slot, start, lod, weight, rays.reach, rays.steps, 0u,
        TERRAIN_PLANE * weight);

      coords[layer] = hit.xy;
      heights[layer] = textureSampleLevel(textures[slot], texture_sampler, hit.xy, lod).r;
      displacements[layer] = hit.z - TERRAIN_PLANE * weight;
      lods[layer] = lod;

      if (layer == dominant) {
        dominant_coord = hit.xy;
        dominant_depth = hit.z;
        dominant_lod = lod;
      }
    }
  }

  // Blending by height: each layer shares by how far its weight plus height reaches into a band below the highest. At a
  // height blend of 0 the mask alone decides.
  let present: vec4<f32> = step(vec4<f32>(TERRAIN_LAYER_LEAST + 1e-6), weights);
  var blended: vec4<f32> = weights;

  if (is_marched && camera.parallax_mix.x * fade > 0.0) {
    let keys: vec4<f32> = (weights + heights * camera.parallax_mix.x) * present - (1.0 - present);
    let top: f32 = max(max(keys.x, keys.y), max(keys.z, keys.w));
    let shares: vec4<f32> = max(keys - (top - TERRAIN_BLEND_BAND), vec4<f32>(0.0)) * present;

    blended = mix(weights, shares / max(dot(shares, vec4<f32>(1.0)), 1e-4), camera.parallax_mix.x * fade);
  }

  for (var layer: u32 = 0u; layer < 4u; layer++) {
    let weight: f32 = blended[layer];

    if (weight <= TERRAIN_LAYER_LEAST || present[layer] < 0.5) {
      continue;
    }

    // The march's offset of the layer, in the surface's own coordinates.
    let moved: vec2<f32> = hex_back(nearest, coords[layer] - start);
    let read: TerrainRead = terrain_sample(surface.terrain.details[layer], surface.terrain.normal_maps[layer],
      is_gloss_packed(surface.gloss_normal_maps, layer), tiles, shown, is_hex_tiled, coords[layer], uv + moved, dx, dy);
    var height: f32 = heights[layer];

    if (is_marched && is_hex_tiled) {
      height = terrain_height(surface.terrain.heights[layer], tiles, read.shares, uv + moved, lods[layer]);
    }

    out.detail += read.picture.detail * weight;
    out.normal += read.picture.normal * weight;
    out.gloss += read.picture.gloss * weight;
    out.cavity += (1.0 - height * height) * weight;
    out.sink += (1.0 - height) * weight;
    out.displacement += displacements[layer] * weight;
    terrain_moved += moved * weight;
  }

  if (is_marched) {
    terrain_moved /= max(camera.parallax.z / RELIEF_GRAZING, 1e-4);
    is_terrain_marched = true;
  }

  out.normal.z *= 0.5;
  out.cavity = select(0.0, out.cavity * RELIEF_CAVITY * camera.parallax_mix.y * fade, is_marched);
  out.sink = select(0.0, out.sink, is_marched);
  // The relief's depth is in the detail's coordinate, which repeats `detail_scale` times in the base's.
  out.displacement *= camera.parallax.z * fade * in.repeat_extent / max(surface.detail_scale, 1e-6);

  if (is_marched) {
    out.clearance = relief_clearance(surface.terrain.heights[dominant], dominant_coord, dominant_lod,
      weights[dominant], rays.reach, 0u);
  }

  if (rays.is_lit) {
    let slot: u32 = surface.terrain.heights[dominant];
    let shadow: f32 = relief_shadow(slot, vec3<f32>(dominant_coord, dominant_depth), dominant_lod,
      weights[dominant], rays.to_sun, 0u);

    out.relief = mix(1.0, shadow, camera.parallax_light.w);
  }

  return out;
}

fn shade(in: GBufferVarying, base: vec4<f32>, at: Footprint) -> GBufferOutput {
  let surface: Surface = surfaces[in.surface];
  let scale: f32 = surface.detail_scale;
  // The detail follows the parallax with its base: read unmoved, it would lie over the surface as a clear sheet the
  // base slides under.
  let detail_uv: vec2<f32> = at.uv * scale;
  let detail_dx: vec2<f32> = at.dx * scale;
  let detail_dy: vec2<f32> = at.dy * scale;
  let is_textured: f32 = camera.switches.x;
  let is_normal_mapped: f32 = camera.switches.y;
  var diffuse: vec3<f32> = base.rgb;
  var normal: vec3<f32> = normalize(in.normal);
  var gloss: f32 = DEFAULT_GLOSS;
  var detail: vec4<f32> = vec4<f32>(0.5);

  let is_terrain: bool = IS_TERRAIN_DRAW;
  var relief: f32 = at.relief;
  var sink: f32 = at.sink;
  var clearance: f32 = at.clearance;
  var displacement: f32 = at.displacement;

  diffuse *= 1.0 - at.cavity;

  if (is_terrain) {
    let terrain: TerrainTexel = terrain_texel(in, surface, at, detail_uv, detail_dx, detail_dy);
    let weight: f32 = is_normal_mapped * is_textured;

    diffuse *= terrain.detail * 2.0 * (1.0 - terrain.cavity);
    relief = terrain.relief;
    sink = terrain.sink;
    clearance = terrain.clearance;
    displacement = terrain.displacement;
    normal = normalize(mix(normal, normalize(in.tangent * terrain.normal.x + in.binormal * terrain.normal.y +
      in.normal * terrain.normal.z), weight));
    gloss = mix(DEFAULT_GLOSS, terrain.gloss, weight);
  } else if ((surface.flags & SURFACE_HAS_DETAIL) != 0u) {
    detail = sample_slot(surface.textures[SLOT_DETAIL], detail_uv, detail_dx, detail_dy);
    diffuse *= detail.rgb * 2.0;
  }

  // A leaf lit as foliage uses only its normal map's tilt, over an upright normal.
  var leaf_tilt: vec2<f32> = vec2<f32>(0.0);

  if (!is_terrain && (surface.flags & SURFACE_HAS_NORMAL_MAP) != 0u) {
    let is_packed: bool = is_gloss_packed(surface.gloss_normal_maps, NORMAL_MAP_OWN);
    let texel: vec4<f32> = sample_slot(surface.textures[SLOT_NORMAL_MAP], at.uv, at.dx, at.dy);
    var tangent_normal: vec3<f32> = unpack_normal(texel, is_packed) +
      normal_correction(surface.textures[SLOT_NORMAL_CORRECTION], at.uv, at.dx, at.dy);
    // Gloss of the detail about a half, which scales the gloss of the surface's own map.
    var detail_gloss: f32 = detail.a;

    leaf_tilt = tangent_normal.xy * is_normal_mapped * is_textured;

    if ((surface.flags & SURFACE_HAS_DETAIL_NORMAL_MAP) != 0u) {
      let detail_texel: vec4<f32> = sample_slot(surface.textures[SLOT_DETAIL_NORMAL_MAP], detail_uv, detail_dx,
        detail_dy);
      let is_detail_packed: bool = is_gloss_packed(surface.gloss_normal_maps, NORMAL_MAP_DETAIL);

      tangent_normal += unpack_normal(detail_texel, is_detail_packed) +
        normal_correction(surface.textures[SLOT_DETAIL_NORMAL_CORRECTION], detail_uv, detail_dx, detail_dy);
      detail_gloss = select(detail_gloss, detail_texel.x, is_detail_packed);
    }

    let mapped: vec3<f32> = normalize(in.tangent * tangent_normal.x + in.binormal * tangent_normal.y
      + in.normal * tangent_normal.z);
    let mapped_gloss: f32 = select(DEFAULT_GLOSS, texel.x * texel.x * (detail_gloss * 2.0), is_packed);
    let weight: f32 = is_normal_mapped * is_textured;

    normal = normalize(mix(normal, mapped, weight));
    gloss = mix(DEFAULT_GLOSS, mapped_gloss, weight);
  }

  // A leaf's normal points up, tilted by its normal map and more when wet, so the sun lights a crown from above and
  // through it from behind.
  let is_flora: bool = HAS_FOLIAGE && in.flora.x > 0.5;

  if (is_flora) {
    let tilt: vec2<f32> = leaf_tilt * max(5.0 * in.flora.y, 3.0);

    normal = normalize((camera.view * vec4<f32>(tilt.x, 1.0, tilt.y, 0.0)).xyz);
  }

  // A terrain is lit by its base's alpha, `deffer_impl_flat`'s `Ne.w = D.w`.
  var hemi: f32 = select(in.hemi, base.a, is_terrain);
  var sun: f32 = 1.0;

  if (HAS_HEMI && (surface.flags & SURFACE_HAS_HEMI) != 0u) {
    let lightmap: vec4<f32> = sample_slot(surface.textures[SLOT_HEMI], at.lightmap, at.lightmap_dx, at.lightmap_dy);

    hemi = lightmap.a;
    sun = lightmap.g;
  }

  // On a terrain and a marched steep surface the sun term is the share the parallax occlusion leaves, for the sun pass.
  // The baked sun is unused, as in the deferred engines.
  let is_relief: bool = HAS_PARALLAX && at.is_relief;

  if (is_terrain || is_relief) {
    sun = relief;
  }

  // On a self-lit surface the sun term is its own fill, which the sun pass adds to its light.
  let is_emissive: bool = HAS_EMISSION && surface.emission > 0.0;

  if (is_emissive) {
    sun = surface.emission / EMISSIVE_LIGHT;
  }

  var out: GBufferOutput;

  out.albedo = vec4<f32>(mix(untextured_color(surface.color), diffuse, is_textured), gloss);
  out.normal = octahedral_encode(normal);
  // The alpha holds flags: selected, which the present pass outlines, self-lit, foliage, terrain, relief, plant and
  // moved.
  out.material = vec4<f32>(hemi, sun, surface.slice,
    encode_gbuffer_flags(is_selected(in.entry), is_emissive, is_flora, is_terrain, is_relief,
      HAS_FOLIAGE && in.flora.z > 0.5, is_moved(in.moved)));

  // The place that showed this point in the last frame. A relief slides over its drawn surface as the eye moves.
  var before: vec3<f32> = in.world + in.moved;

  if (HAS_PARALLAX || IS_TERRAIN_DRAW) {
    before += relief_moved(in, displacement);
  }

  out.motion = camera_motion(in.world, before);
  // Clearance is stored as 1 minus itself, so a target cleared to 0 means no relief.
  out.relief = vec2<f32>(sink, 1.0 - clearance);

  return out;
}

@fragment
fn fs_opaque(in: GBufferVarying) -> GBufferOutput {
  let at: Footprint = steep_footprint(in, take_footprint(in));

  if (is_off_wire(in)) {
    discard;
  }

  return wired(surfaces_shown(in, at, shade(in, base_texel(in, at), at)));
}

// Returns the size of a slot's texture file, from which the alpha test counts its mips, so a cut-out keeps its coverage
// whichever mips are resident.
fn file_size(slot: u32) -> vec2<f32> {
  return vec2<f32>(max(texture_sizes[slot], textureDimensions(textures[slot])));
}

// Returns whether a cut-out texel is cut, by `common/cut_out`.
fn is_cut(in: GBufferVarying, base: vec4<f32>, at: Footprint) -> bool {
  let surface: Surface = surfaces[in.surface];

  return is_alpha_cut(base.a, file_size(surface.textures[SLOT_BASE]), at.dx, at.dy, surface.alpha_reference);
}

// Draws a cut-out surface's depth before the G-buffer, cut as `fs_cut_out` cuts it. The cut-out draw then shades only
// at equal depth, once a pixel however many layers overlap.
@fragment
fn fs_depth_cut_out(in: GBufferVarying) {
  let at: Footprint = steep_footprint(in, take_footprint(in));
  let base: vec4<f32> = base_texel(in, at);

  if (is_off_wire(in) || ((!IS_INSPECTED || (camera.modes.x < 0.5 && camera.modes.z < 0.5)) && is_cut(in, base, at))) {
    discard;
  }
}

// Draws an opaque surface's depth before the G-buffer, where the frame asks for a depth pass. The opaque draw then
// shades only at equal depth, once a pixel however many layers overlap.
@fragment
fn fs_depth_opaque(in: GBufferVarying) {
}

@fragment
fn fs_cut_out(in: GBufferVarying) -> GBufferOutput {
  let at: Footprint = steep_footprint(in, take_footprint(in));
  let base: vec4<f32> = base_texel(in, at);
  let is_off: bool = is_off_wire(in);

  // A wireframe, or a view that draws every surface solid, ignores the alpha.
  if (is_off || ((!IS_INSPECTED || (camera.modes.x < 0.5 && camera.modes.z < 0.5)) && is_cut(in, base, at))) {
    discard;
  }

  return wired(surfaces_shown(in, at, shade(in, base, at)));
}

// Amount the overdraw debug view adds to the light target for each surface drawn over a pixel.
const OVERDRAW_LAYER: vec4<f32> = vec4<f32>(1.0, 0.0, 0.0, 0.0);

@fragment
fn fs_overdraw(in: GBufferVarying) -> @location(0) vec4<f32> {
  return OVERDRAW_LAYER;
}

// Counts a cut-out surface only where its alpha keeps it.
@fragment
fn fs_overdraw_cut_out(in: GBufferVarying) -> @location(0) vec4<f32> {
  let at: Footprint = steep_footprint(in, take_footprint(in));

  if (is_cut(in, base_texel(in, at), at)) {
    discard;
  }

  return OVERDRAW_LAYER;
}

// Returns a pick's texel: the static mark, the cluster and place drawn, and the depth's bits.
fn pick_texel(in: GBufferVarying) -> vec4<u32> {
  return vec4<u32>(1u, in.entry.x, in.entry.y, bitcast<u32>(in.clip.z));
}

@fragment
fn fs_pick_opaque(in: GBufferVarying) -> @location(0) vec4<u32> {
  return pick_texel(in);
}

// Cuts as the G-buffer does, after the steep parallax, so a click between leaves picks what is behind them.
@fragment
fn fs_pick_cut_out(in: GBufferVarying) -> @location(0) vec4<u32> {
  let at: Footprint = steep_footprint(in, take_footprint(in));

  if (is_cut(in, base_texel(in, at), at)) {
    discard;
  }

  return pick_texel(in);
}

// Alpha above which a click meets a blended translucent texel. It includes the clearest glass (a gauge's is a fiftieth)
// and excludes the empty texels around a blended fence's wires.
const PICK_SHOWN: f32 = 0.5 / 255.0;

// Picks a translucent surface that is blended over what is behind it, where its texel shows and passes its alpha
// reference. Added or multiplied light, such as a glow or a halo, is not picked.
@fragment
fn fs_pick_translucent(in: GBufferVarying) -> @location(0) vec4<u32> {
  let at: Footprint = take_footprint(in);
  let surface: Surface = surfaces[in.surface];
  let base: vec4<f32> = base_texel(in, at);

  if ((surface.flags & (SURFACE_IS_ADDED | SURFACE_IS_MULTIPLIED)) != 0u ||
    base.a <= max(surface.alpha_reference, PICK_SHOWN)) {
    discard;
  }

  return pick_texel(in);
}

// Spawned models marked by a view's helpers (`HelpersFeature::to_marks`): each one's place and its colour as
// `unpack4x8unorm` reads it, sorted by place. Only the helper marks pass binds it.
@group(3) @binding(0) var<storage, read> helper_marks: array<vec2<u32>>;

// Draws a spawned model's visible fragment in its helper's colour, and discards a model without a mark. The place is
// found by binary search.
@fragment
fn fs_helper_mark(in: GBufferVarying) -> @location(0) vec4<f32> {
  let place: u32 = in.entry.y;
  var low: u32 = 0u;
  var high: u32 = arrayLength(&helper_marks);

  while (low < high) {
    let middle: u32 = (low + high) / 2u;

    if (helper_marks[middle].x < place) {
      low = middle + 1u;
    } else {
      high = middle;
    }
  }

  if (low >= arrayLength(&helper_marks) || helper_marks[low].x != place) {
    discard;
  }

  return unpack4x8unorm(helper_marks[low].y);
}

// Draws a cut-out caster's depth into a shadow map, cut as the G-buffer cuts it, so light falls between its leaves.
//
// The base is read at the mip of the footprint's longer side without anisotropic taps, which a depth cut does not need.
// The cut raises the alpha by the same mip.
@fragment
fn fs_shadow_cut_out(in: GBufferVarying) {
  let at: Footprint = take_footprint(in);
  let surface: Surface = surfaces[in.surface];
  var base: vec4<f32> = vec4<f32>(1.0);
  var mip: f32 = 0.0;

  if ((surface.flags & SURFACE_HAS_BASE) != 0u) {
    let slot: u32 = surface.textures[SLOT_BASE];

    mip = footprint_mip(file_size(slot), at.dx, at.dy);
    base = textureSampleLevel(textures[slot], texture_sampler, at.uv,
      footprint_mip(vec2<f32>(textureDimensions(textures[slot])), at.dx, at.dy));
  }

  if (is_alpha_cut_at(base.a, mip, surface.alpha_reference)) {
    discard;
  }
}
