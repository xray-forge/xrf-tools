// Flags in the alpha of the G-buffer's material target, one bit each.
//
// - `SELECTED`: outlined by the present.
// - `EMISSIVE`: self-lit, its light filled by the sun pass.
// - `FLORA`: lit as foliage, which passes light through from behind.
// - `TERRAIN`: reflects the sky where a reflection meets nothing.
// - `PLANT`: grass, a swaying tree's leaves and tree impostors, which rain does not wet and which reflect little.
// - `MOVED`: swayed by the wind since the last frame, so its motion does not fully carry its shading.
// - `GRASS`: casts contact shadows only as far as the grass's shadows reach.
const GBUFFER_FLAG_SELECTED: u32 = 128u;
const GBUFFER_FLAG_EMISSIVE: u32 = 64u;
const GBUFFER_FLAG_FLORA: u32 = 32u;
const GBUFFER_FLAG_TERRAIN: u32 = 16u;
const GBUFFER_FLAG_PLANT: u32 = 8u;
// Steep surface marched by the parallax occlusion, whose sun term is its relief's shadow.
const GBUFFER_FLAG_RELIEF: u32 = 4u;
const GBUFFER_FLAG_MOVED: u32 = 2u;
const GBUFFER_FLAG_GRASS: u32 = 1u;
// Brightest light `accum_emissive.ps` fills a self-lit surface with. A self-lit pixel's sun channel holds its own fill
// divided by this, in place of a sun term.
const EMISSIVE_LIGHT: f32 = 16.0;
// Least movement of a surface by itself since the last frame that counts as moved, in metres.
const MOVED_THRESHOLD: f32 = 1e-4;

fn encode_gbuffer_flags(
  is_selected: bool,
  is_emissive: bool,
  is_flora: bool,
  is_terrain: bool,
  is_relief: bool,
  is_plant: bool,
  has_moved: bool,
) -> f32 {
  let flags: u32 = select(0u, GBUFFER_FLAG_SELECTED, is_selected) | select(0u, GBUFFER_FLAG_EMISSIVE, is_emissive) |
    select(0u, GBUFFER_FLAG_FLORA, is_flora) | select(0u, GBUFFER_FLAG_TERRAIN, is_terrain) |
    select(0u, GBUFFER_FLAG_RELIEF, is_relief) | select(0u, GBUFFER_FLAG_PLANT, is_plant) |
    select(0u, GBUFFER_FLAG_MOVED, has_moved);

  return f32(flags) / 255.0;
}

// Returns whether a surface's own movement `moved` since the last frame counts as moved.
fn is_moved(moved: vec3<f32>) -> bool {
  return dot(moved, moved) > MOVED_THRESHOLD * MOVED_THRESHOLD;
}

fn has_gbuffer_flag(flags: f32, flag: u32) -> bool {
  return (u32(round(flags * 255.0)) & flag) != 0u;
}
