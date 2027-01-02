#import "generated/structs"

// Grass records, as `scene/level/grass/grass_level.rs` writes them. `GrassParams` is declared in
// `feature/scene/grass/grass_uniform.rs`, `GrassModel` in `scene/level/grass/grass_model_record.rs`, and `GrassSlot` is
// the contract's `RenderGrassSlot`.

// Steps of a packed ground normal's `x` and of its `z`.
const GROUND_NORMAL_STEPS: u32 = 1024u;

// Words of a cached slot's key: its world slot on each axis, the generation it was planted under, and its tuft count.
const GRASS_KEY_WORDS: u32 = 4u;

// Models that may share a slot.
const GRASS_LAYERS: u32 = 4u;

// Floats of a collision triangle: its three corners.
const GRASS_TRIANGLE_FLOATS: u32 = 9u;

// Slope limit that means no limit, a right angle, and the largest share a tuft's own limit is lowered by.
const SLOPE_NONE: f32 = 1.5707;
const SLOPE_THINNING: f32 = 0.2;

// Material table slice that lights the grass: the default Blinn's `(1 + 0.5) / 4` as the G-buffer packs it, 8 of 31
// steps over four thirds.
const GRASS_MATERIAL_SLICE: f32 = 32.0 / 93.0;

// Model of a layer that plants nothing.
const GRASS_NO_MODEL: u32 = 0xffu;

// Side of a slot in metres, `RenderSceneGrass::SLOT_METERS`.
const GRASS_SLOT_METERS: f32 = 2.0;

// Places of the values in a slot's light.
const GRASS_LIGHT_SUN: u32 = 0u;
const GRASS_LIGHT_SKY_VISIBILITY: u32 = 1u;
const GRASS_LIGHT_RED: u32 = 2u;
const GRASS_LIGHT_GREEN: u32 = 3u;
const GRASS_LIGHT_BLUE: u32 = 4u;

// Returns the model a slot plants in `layer`, or `GRASS_NO_MODEL`.
fn grass_slot_model(slot: GrassSlot, layer: u32) -> u32 {
  return (slot.models >> (layer * 8u)) & 0xffu;
}

// Returns the densities of a slot's `layer`, four bits a corner.
fn grass_slot_densities(slot: GrassSlot, layer: u32) -> u32 {
  return (slot.densities[layer / 2u] >> (16u * (layer % 2u))) & 0xffffu;
}

// Returns a slot's light value at `place` (`GRASS_LIGHT_*`), 0 to 1.
fn grass_slot_light(slot: GrassSlot, place: u32) -> f32 {
  return f32((slot.light >> (place * 4u)) & 0xfu) / 15.0;
}

// Least sky visibility of a tuft, about what the ground in a wood's shade takes. A slot stores its light in sixteen
// steps, so a dim one reads none at all, which alone would leave its tufts black on lit ground.
const GRASS_LEAST_SKY_VISIBILITY: f32 = 0.15;

// Returns the sky visibility of a slot's tufts.
fn grass_slot_sky_visibility(slot: GrassSlot) -> f32 {
  return max(grass_slot_light(slot, GRASS_LIGHT_SKY_VISIBILITY), GRASS_LEAST_SKY_VISIBILITY);
}
