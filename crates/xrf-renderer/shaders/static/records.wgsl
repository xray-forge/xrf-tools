#import "generated/structs"

// What the static scene's records mean beyond their layout, which `generated/structs` declares from Rust.

// A surface's texture slots, by their place in its `textures`, as `StaticSurface` orders them; water's take the
// detail's, the bump's and its companion's places.
const SLOT_BASE: u32 = 0u;
const SLOT_DETAIL: u32 = 1u;
const SLOT_BUMP: u32 = 2u;
const SLOT_BUMP_COMPANION: u32 = 3u;
const SLOT_DETAIL_BUMP: u32 = 4u;
const SLOT_DETAIL_BUMP_COMPANION: u32 = 5u;
const SLOT_HEMI: u32 = 6u;
// A blended level surface's lightmap, in the detail slot its forward pass reads no detail from.
const SLOT_LIGHTMAP: u32 = 1u;
const SLOT_ENVIRONMENT: u32 = 7u;
const SLOT_WATER_NORMAL: u32 = 1u;
const SLOT_FOAM: u32 = 2u;
const SLOT_DISTORTION: u32 = 3u;

const IMPOSTOR_FACETS: u32 = 8u;

// What an impostor's level of detail draws of its clump: its trees, itself, or both while one fades into the other.
const LOD_TREES: u32 = 1u;
const LOD_IMPOSTOR: u32 = 2u;

// A row no impostor decides.
const NO_LOD: u32 = 0xffffffffu;

// A row's band word, as `StaticRow::pack_band` lays it: its progressive band and the bands its mesh has in four bits
// each, and the slide windows they share in sixteen.
fn row_band(word: u32) -> u32 {
  return word & 15u;
}

fn row_bands(word: u32) -> u32 {
  return (word >> 4u) & 15u;
}

fn row_windows(word: u32) -> u32 {
  return (word >> 8u) & 0xffffu;
}

// The band word's bit of a row whose place is movable (`StaticRow::MOVABLE`).
const ROW_MOVABLE: u32 = 0x1000000u;

fn is_row_movable(word: u32) -> bool {
  return (word & ROW_MOVABLE) != 0u;
}

// The band word's bit of a row whose place is first person (`StaticRow::FIRST_PERSON`).
const ROW_FIRST_PERSON: u32 = 0x2000000u;

fn is_row_first_person(word: u32) -> bool {
  return (word & ROW_FIRST_PERSON) != 0u;
}

// A place's skin `w`: the bit of a movable place, whose last frame's transform follows its bone matrices as three
// rows; the bit of a first-person one, whose transform is from the eye's space, movable too; and the bits counting its
// bones (`StaticPlace::MOVABLE`, `StaticPlace::FIRST_PERSON`, `StaticPlace::BONES`).
const PLACE_MOVABLE: u32 = 0x80000000u;
const PLACE_FIRST_PERSON: u32 = 0x40000000u;
const PLACE_BONES: u32 = 0x3fffffffu;

// The batches as `StaticBatch::ALL` orders them: those the G-buffer draws and shadows cast first, then the water's up
// to `WATER_BATCH_END`, then the translucent surfaces', wall marks' and strictly sorted translucent surfaces'.
const DEFERRED_BATCH_COUNT: u32 = 14u;
const WATER_BATCH_END: u32 = 17u;
// The layouts a slot's batch draws, as `StaticLayout` orders them, and the trees' among them.
const LAYOUT_COUNT: u32 = 3u;
const TREE_LAYOUT: u32 = 1u;

// The surface passes a layout has a draw list of each of after every batch's, as `StaticSurfacePass` orders them: the
// refractive glass, then the distortion.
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
// An object the level stores as a tree, which the wind leaves standing.
const SURFACE_NO_WIND: u32 = 2097152u;
// A terrain's, which lays four details and their bumps over its base by its mask, lit by its base's alpha.
const SURFACE_IS_TERRAIN: u32 = 4194304u;
// A faded surface drawn as `particle_alphaonly` draws it: grey by its faded alpha in every channel.
const SURFACE_IS_FADED_ALPHA: u32 = 8388608u;
// A surface casting no shadow, whose script declares no shadow element.
const SURFACE_IS_SHADOWLESS: u32 = 16777216u;
// A level surface the engines' steep parallax reaches, its height in its bump pair's second's alpha.
const SURFACE_IS_STEEP: u32 = 33554432u;
const SURFACE_HAS_LIGHTMAP: u32 = 67108864u;
// A translucent surface drawn into the distortion target too, by its `distortion` texture.
const SURFACE_IS_DISTORTING: u32 = 134217728u;
// Glass, which the refractive glass draws.
const SURFACE_IS_GLASS: u32 = 268435456u;
// A level surface the engines leave flat, its bump pair's second's alpha a height the parallax occlusion marches.
const SURFACE_IS_RELIEF_BUMPED: u32 = 536870912u;
// A translucent surface drawn unlit, its texel times the rim's fade (`model_distort` into a particle program).
const SURFACE_IS_FADED: u32 = 1073741824u;
// A faded surface whose fade faces the eye instead (`model_distort_inv`).
const SURFACE_IS_FADED_FACING: u32 = 2147483648u;

// Vertices one cluster's draw spans: 128 triangles, those past its own collapsed.
const CLUSTER_VERTICES: u32 = 384u;

// The hemisphere a cube gives along a world normal, each axis's face on the side it points to weighed by how far it
// points along it.
fn cube_hemi(cube: vec4<u32>, normal: vec3<f32>) -> f32 {
  let first: vec4<f32> = unpack4x8unorm(cube.x);
  let second: vec4<f32> = unpack4x8unorm(cube.y);
  let positive: vec3<f32> = first.xyz;
  let negative: vec3<f32> = vec3<f32>(first.w, second.x, second.y);

  return saturate(dot(select(positive, negative, normal < vec3<f32>(0.0)), abs(normal)));
}

// The weight under which a terrain's layer is left unread: what it would add is below a channel's rounding, and a mask
// mostly weighs one or two layers, so most texels skip most of the four.
const TERRAIN_LAYER_LEAST: f32 = 0.004;
