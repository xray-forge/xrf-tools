#import "generated/structs"

// Grass records, as `feature/scene/grass/level/grass_level.rs` writes them. `GrassParams` is declared in
// `feature/scene/grass/grass_uniform.rs`, and `GrassModel` in `feature/scene/grass/level/grass_model_record.rs`.

// Steps of a packed ground normal's `x` and of its `z`.
const GROUND_NORMAL_STEPS: u32 = 1024u;

// Words of a cached slot's key: its world slot on each axis, the generation it was planted under, and its tuft count.
const GRASS_KEY_WORDS: u32 = 4u;

// Words of a planted slot in the level's records: its sixteen stored bytes, then its triangle bin's start and length.
const GRASS_SLOT_WORDS: u32 = 6u;

// Floats of a collision triangle: its three corners.
const GRASS_TRIANGLE_FLOATS: u32 = 9u;

// Slope limit that means no limit, a right angle, and the largest share a tuft's own limit is lowered by.
const SLOPE_NONE: f32 = 1.5707;
const SLOPE_THINNING: f32 = 0.2;

// Material table slice that lights the grass: the default Blinn's `(1 + 0.5) / 4` as the G-buffer packs it, 8 of 31
// steps over four thirds.
const GRASS_MATERIAL_SLICE: f32 = 32.0 / 93.0;

// `DetailSlot::ID_Empty`: marks a model a slot does not plant.
const GRASS_EMPTY_ID: u32 = 0x3fu;

// Side of a detail slot in metres, `dm_slot_size`.
const GRASS_SLOT_METERS: f32 = 2.0;

// Places of the light values in a slot's second stored word: `c_dir`, `c_hemi`, `c_r`, `c_g`, `c_b`.
const GRASS_LIGHT_SUN: u32 = 0u;
const GRASS_LIGHT_HEMI: u32 = 1u;
const GRASS_LIGHT_RED: u32 = 2u;
const GRASS_LIGHT_GREEN: u32 = 3u;
const GRASS_LIGHT_BLUE: u32 = 4u;

// Returns a slot's base and top in metres from its first stored word: `y_base` in fifths of a metre from -200,
// `y_height` in tenths above it.
fn grass_slot_heights(first: u32) -> vec2<f32> {
  let base: f32 = f32(first & 0xfffu) * 0.2 - 200.0;

  return vec2<f32>(base, base + f32((first >> 12u) & 0xffu) * 0.1);
}

// Returns the light value at `place` (`GRASS_LIGHT_*`) of a slot's second stored word, 0 to 1: four bits each from bit
// 12.
fn grass_slot_light(second: u32, place: u32) -> f32 {
  return f32((second >> (12u + place * 4u)) & 0xfu) / 15.0;
}

// Least hemisphere a tuft is lit by, about what the ground in a wood's shade takes. A slot stores its light in sixteen
// steps, so a dim one reads none at all, which alone would leave its tufts black on lit ground.
const GRASS_LEAST_HEMI: f32 = 0.15;

// Returns the hemisphere a slot's tufts are lit by, from its second stored word.
fn grass_slot_hemi(second: u32) -> f32 {
  return max(grass_slot_light(second, GRASS_LIGHT_HEMI), GRASS_LEAST_HEMI);
}
