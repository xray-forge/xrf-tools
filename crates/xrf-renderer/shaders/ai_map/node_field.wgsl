#import "common/camera"
#import "common/debug_colours"
#import "common/fullscreen"

// Debug view of a level's AI map (`level.ai`), written over the light target with alpha one where a node is shown and
// zero elsewhere.
//
// A pixel's cell is packed as in `CLevelGraph::vertex_id`, and the cell's node nearest the pixel's height within range
// is taken. It is shown as a grey cover value or a missing-links colour, with cell edges darkened.

#import "generated/ai_map/node_field"

// Fields of a node to show, `AiMapField`.
const FIELD_HIGH_COVER: u32 = 0u;
const FIELD_LOW_COVER: u32 = 1u;
const FIELD_LINKS: u32 = 2u;

// Range below and above a node's height at which a surface still shows the node, in metres. It covers the ground and
// low objects on it, but not a roof or a floor above.
const NODE_BELOW: f32 = 0.5;
const NODE_ABOVE: f32 = 2.0;

// Share of a node's value kept at its cell's edge, over a band one drawn pixel wide, and the largest share of a cell a
// pixel may span for edges to be drawn.
const CELL_EDGE_KEPT: f32 = 0.6;
const CELL_EDGE_SPAN: f32 = 0.25;

// Returns the mean of four 4-bit covers, the first in the lowest bits, from 0 to 1.
fn cover_mean(covers: u32) -> f32 {
  let sum: u32 = (covers & 0xFu) + ((covers >> 4u) & 0xFu) + ((covers >> 8u) & 0xFu) + ((covers >> 12u) & 0xFu);

  return f32(sum) / 60.0;
}

@fragment
fn fs_node_field(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let texel: vec2<i32> = vec2<i32>(in.clip.xy);
  let depth: f32 = textureLoad(depth_target, texel, 0);
  let position: vec3<f32> = camera_view_position(in.clip.xy, depth);
  let world: vec3<f32> = (transpose(camera.view) * vec4<f32>(position, 0.0)).xyz + camera.position.xyz;
  // Engine ground plane in cells from the grid's corner; the engine's `z` is the renderer's negated. A node stands at
  // its cell's centre, which the half moves to a whole number.
  let grid: vec2<f32> = (vec2<f32>(world.x, -world.z) - ai_map.origin.xy) / ai_map.origin.z + 0.5;
  // Derivatives must be taken before any branch, while every pixel of the quad still runs.
  let pixel_cells: vec2<f32> = max(fwidth(grid), vec2<f32>(1e-6));

  if (depth <= 0.0) {
    return vec4<f32>(0.0);
  }

  let cell: vec2<i32> = vec2<i32>(floor(grid));
  let row_length: i32 = i32(ai_map.cells.x);

  if (any(cell < vec2<i32>(0)) || cell.x >= i32(ai_map.cells.y) || cell.y >= row_length) {
    return vec4<f32>(0.0);
  }

  let entry: u32 = cells[u32(cell.x * row_length + cell.y)];
  let first: u32 = entry >> 8u;
  var found: u32 = 0xFFFFFFFFu;
  var nearest: f32 = NODE_ABOVE + NODE_BELOW;

  for (var index: u32 = first; index < first + (entry & 0xFFu); index++) {
    let height: f32 = f32(nodes[index * 2u] & 0xFFFFu) / 65535.0 * ai_map.height + ai_map.origin.w;
    let above: f32 = world.y - height;

    if (above >= -NODE_BELOW && above <= NODE_ABOVE && abs(above) < nearest) {
      nearest = abs(above);
      found = index;
    }
  }

  if (found == 0xFFFFFFFFu) {
    return vec4<f32>(0.0);
  }

  var shown: vec3<f32>;

  switch (ai_map.cells.z) {
    case FIELD_HIGH_COVER: {
      shown = vec3<f32>(cover_mean(nodes[found * 2u + 1u] & 0xFFFFu));
    }
    case FIELD_LOW_COVER: {
      shown = vec3<f32>(cover_mean(nodes[found * 2u + 1u] >> 16u));
    }
    case FIELD_LINKS, default: {
      shown = missing_links_colour(countOneBits((nodes[found * 2u] >> 16u) & 0xFu));
    }
  }

  let inside: vec2<f32> = fract(grid);
  let from_edge: vec2<f32> = min(inside, 1.0 - inside) / pixel_cells;

  if (max(pixel_cells.x, pixel_cells.y) < CELL_EDGE_SPAN && min(from_edge.x, from_edge.y) < 1.0) {
    shown *= CELL_EDGE_KEPT;
  }

  return vec4<f32>(shown, 1.0);
}
