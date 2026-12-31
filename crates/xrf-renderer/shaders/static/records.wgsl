#import "generated/structs"

// Meaning of the static scene's records, whose layout `generated/structs` declares from Rust.

// Indices of a surface's texture slots in its `textures`, in `StaticSurface`'s order. Water uses the places of the
// detail, the bump and its companion.
const SLOT_BASE: u32 = 0u;
const SLOT_DETAIL: u32 = 1u;
const SLOT_BUMP: u32 = 2u;
const SLOT_BUMP_COMPANION: u32 = 3u;
const SLOT_DETAIL_BUMP: u32 = 4u;
const SLOT_DETAIL_BUMP_COMPANION: u32 = 5u;
const SLOT_HEMI: u32 = 6u;
// Lightmap of a blended level surface, in the detail slot, since its forward pass reads no detail.
const SLOT_LIGHTMAP: u32 = 1u;
const SLOT_ENVIRONMENT: u32 = 7u;
const SLOT_WATER_NORMAL: u32 = 1u;
const SLOT_FOAM: u32 = 2u;
const SLOT_DISTORTION: u32 = 3u;

const IMPOSTOR_FACETS: u32 = 8u;

// Flags of what a clump draws: its trees, its impostor, or both while one fades into the other.
const LOD_TREES: u32 = 1u;
const LOD_IMPOSTOR: u32 = 2u;

// Mark of a row without an impostor.
const NO_LOD: u32 = 0xffffffffu;

// A row's band word, as `StaticRow::pack_band` lays it out: its band and its mesh's band count in four bits each, then
// their shared slide window count in sixteen.
fn row_band(word: u32) -> u32 {
  return word & 15u;
}

fn row_bands(word: u32) -> u32 {
  return (word >> 4u) & 15u;
}

fn row_windows(word: u32) -> u32 {
  return (word >> 8u) & 0xffffu;
}

// Bit of a movable row in the band word (`StaticRow::MOVABLE`).
const ROW_MOVABLE: u32 = 0x1000000u;

fn is_row_movable(word: u32) -> bool {
  return (word & ROW_MOVABLE) != 0u;
}

// Bit of a first-person row in the band word (`StaticRow::FIRST_PERSON`).
const ROW_FIRST_PERSON: u32 = 0x2000000u;

fn is_row_first_person(word: u32) -> bool {
  return (word & ROW_FIRST_PERSON) != 0u;
}

// Bits of a place's skin `w` (`StaticPlace::MOVABLE`, `StaticPlace::FIRST_PERSON`, `StaticPlace::BONES`). A movable
// place keeps last frame's transform after its bone matrices, as three rows. A first-person place is movable too, and
// its transform is from the eye's space. The remaining bits count the bones.
const PLACE_MOVABLE: u32 = 0x80000000u;
const PLACE_FIRST_PERSON: u32 = 0x40000000u;
const PLACE_BONES: u32 = 0x3fffffffu;

// Batch ranges in `StaticBatch::ALL`'s order: first the batches the G-buffer draws and shadows cast, then the water's
// up to `WATER_BATCH_END`, then the translucent, wall mark and strictly sorted translucent ones. The trees that sway in
// the wind are the deferred ones from `SWAYING_BATCH_START` up to `SWAYING_BATCH_END`.
const DEFERRED_BATCH_COUNT: u32 = 16u;
const WATER_BATCH_END: u32 = 19u;
const SWAYING_BATCH_START: u32 = 9u;
const SWAYING_BATCH_END: u32 = 12u;
// Number of vertex layouts (`VertexLayout`).
const LAYOUT_COUNT: u32 = 3u;

// Surface passes in `StaticSurfacePass`'s order, the refractive glass and then the distortion. Each layout has a draw
// list for each, after every batch's.
const SURFACE_PASS_COUNT: u32 = 2u;

const SLOT_SINGLE: u32 = 1u;
const SLOT_LISTED: u32 = 2u;

const SURFACE_HAS_BASE: u32 = 1u;
const SURFACE_HAS_DETAIL: u32 = 2u;
const SURFACE_HAS_BUMP: u32 = 4u;
const SURFACE_HAS_DETAIL_BUMP: u32 = 8u;
const SURFACE_HAS_HEMI: u32 = 16u;
const SURFACE_IS_CUT_OUT: u32 = 32u;
const SURFACE_IS_SOFT_WATER: u32 = 64u;
const SURFACE_IS_EXTENDED_WATER: u32 = 128u;
const SURFACE_IS_REFLECTING: u32 = 256u;
const SURFACE_IS_SPECULAR: u32 = 512u;
const SURFACE_IS_TRANSPARENT: u32 = 1024u;
const SURFACE_IS_FOAMED: u32 = 2048u;
const SURFACE_HAS_WATER_NORMAL: u32 = 4096u;
const SURFACE_HAS_FOAM: u32 = 8192u;
const SURFACE_HAS_DISTORTION: u32 = 16384u;
const SURFACE_IS_ADDED: u32 = 32768u;
const SURFACE_IS_WEIGHTED: u32 = 65536u;
const SURFACE_IS_MULTIPLIED: u32 = 131072u;
const SURFACE_IS_DOUBLED: u32 = 262144u;
const SURFACE_IS_MODEL: u32 = 524288u;
const SURFACE_IS_ENVIRONMENT_MAPPED: u32 = 1048576u;
// Object the level stores as a tree, but the wind does not move.
const SURFACE_NO_WIND: u32 = 2097152u;
// Terrain: four details and their bumps laid over the base by a mask, lit by the base's alpha.
const SURFACE_IS_TERRAIN: u32 = 4194304u;
// Faded surface drawn as `particle_alphaonly` draws it: grey, its faded alpha in every channel.
const SURFACE_IS_FADED_ALPHA: u32 = 8388608u;
// Surface without a shadow, whose script declares no shadow element.
const SURFACE_IS_SHADOWLESS: u32 = 16777216u;
// Level surface with the engines' steep parallax, its height in the alpha of its bump companion.
const SURFACE_IS_STEEP: u32 = 33554432u;
const SURFACE_HAS_LIGHTMAP: u32 = 67108864u;
// Translucent surface also drawn into the distortion target, by its `distortion` texture.
const SURFACE_IS_DISTORTING: u32 = 134217728u;
// Glass, drawn by the refractive glass pass.
const SURFACE_IS_GLASS: u32 = 268435456u;
// Level surface the engines leave flat, whose bump companion's alpha is a height the parallax occlusion marches.
const SURFACE_IS_RELIEF_BUMPED: u32 = 536870912u;
// Translucent surface drawn unlit, its texel times the rim's fade (`model_distort` into a particle program).
const SURFACE_IS_FADED: u32 = 1073741824u;
// Faded surface whose fade is strongest facing the eye (`model_distort_inv`).
const SURFACE_IS_FADED_FACING: u32 = 2147483648u;

// Vertices in one cluster's draw: 128 triangles, with those past the cluster's own collapsed.
const CLUSTER_VERTICES: u32 = 384u;

// Returns a cube's hemisphere along a world normal: on each axis, the face it points to weighed by the size of the
// component.
fn cube_hemi(cube: vec4<u32>, normal: vec3<f32>) -> f32 {
  let first: vec4<f32> = unpack4x8unorm(cube.x);
  let second: vec4<f32> = unpack4x8unorm(cube.y);
  let positive: vec3<f32> = first.xyz;
  let negative: vec3<f32> = vec3<f32>(first.w, second.x, second.y);

  return saturate(dot(select(positive, negative, normal < vec3<f32>(0.0)), abs(normal)));
}

// Weight at or below which a terrain layer is not read. It is under a channel's rounding, and most texels weigh only
// one or two of the four layers.
const TERRAIN_LAYER_LEAST: f32 = 0.004;
