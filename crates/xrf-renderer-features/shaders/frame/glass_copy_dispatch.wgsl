// Writes the dispatch of the glass copy from the cull's early and late glass lists: the whole frame when any refractive
// glass is drawn, zero otherwise, so glass hidden behind nearer surfaces costs no copy.

// The cull's early and late draw arguments, the frame that gives the copy's size, and the dispatch.
#import "generated/frame/glass_copy_dispatch"

// Index of each vertex layout's glass draw list in the cull's arguments (`StaticBatch::get_pass_list`).
override GLASS_LIST_BAKED: u32 = 0u;
override GLASS_LIST_TREE: u32 = 0u;
override GLASS_LIST_MODEL: u32 = 0u;

// Words per indirect draw, and the word that holds its instance count.
const DRAW_WORDS: u32 = 4u;
const DRAW_INSTANCES: u32 = 1u;

// Workgroup side of `frame/glass_copy`.
const COPY_GROUP: u32 = 8u;

// Returns the instances a list draws, early and late together.
fn listed(list: u32) -> u32 {
  return early[list * DRAW_WORDS + DRAW_INSTANCES] + late[list * DRAW_WORDS + DRAW_INSTANCES];
}

@compute @workgroup_size(1)
fn cs_glass_copy_dispatch() {
  let drawn: u32 = listed(GLASS_LIST_BAKED) + listed(GLASS_LIST_TREE) + listed(GLASS_LIST_MODEL);
  let size: vec2<u32> = textureDimensions(scene);
  let groups: vec2<u32> = select(vec2<u32>(0u), (size + COPY_GROUP - 1u) / COPY_GROUP, drawn > 0u);

  dispatch[0] = groups.x;
  dispatch[1] = groups.y;
  dispatch[2] = 1u;
}
