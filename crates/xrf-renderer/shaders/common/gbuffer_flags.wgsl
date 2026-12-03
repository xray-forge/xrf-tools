// The flags the G-buffer's material target holds in its alpha, a bit each: what is selected, which the present
// outlines, what is self-lit, whose light the sun pass fills, what is lit as foliage, which passes light through from
// behind, what is terrain, which reflects the sky where a reflection meets nothing, and what is a plant (grass, a
// swaying tree's leaves however lit and moved, and the impostors standing for trees), which rain does not wet and which
// reflects little, what moved by itself since the last frame (swayed by the wind), whose shading its motion does not
// fully carry, and what is grass, which casts contact shadows only as far as the grass's shadows reach.
const GBUFFER_FLAG_SELECTED: u32 = 128u;
const GBUFFER_FLAG_EMISSIVE: u32 = 64u;
const GBUFFER_FLAG_FLORA: u32 = 32u;
const GBUFFER_FLAG_TERRAIN: u32 = 16u;
const GBUFFER_FLAG_PLANT: u32 = 8u;
// A steep surface the parallax occlusion marched, whose sun term is its relief's shadow, which the sun pass takes.
const GBUFFER_FLAG_RELIEF: u32 = 4u;
const GBUFFER_FLAG_MOVED: u32 = 2u;
const GBUFFER_FLAG_GRASS: u32 = 1u;
// The light `accum_emissive.ps` fills a self-lit surface with, its brightest. A self-lit pixel's sun channel holds its
// own fill over this, which no sun reads there.
const EMISSIVE_LIGHT: f32 = 16.0;
// The least a surface's own movement since the last frame, in metres, that counts as moved.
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

// Whether a surface moved by itself as far as `moved` since the last frame counts as moved.
fn is_moved(moved: vec3<f32>) -> bool {
  return dot(moved, moved) > MOVED_THRESHOLD * MOVED_THRESHOLD;
}

fn has_gbuffer_flag(flags: f32, flag: u32) -> bool {
  return (u32(round(flags * 255.0)) & flag) != 0u;
}
