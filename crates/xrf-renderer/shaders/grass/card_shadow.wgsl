enable wgpu_binding_array;

#import "common/camera"
#import "grass/records"
#import "generated/grass/card_shadow"

// Draws the grass's cards into a sun cascade's map: the triangles `grass/cards.wgsl` wrote this frame, depth only, cut
// out by the model's texture.
//
// Group 2 holds the cards' corners (three floats each), their triangles' records and the models. An unwritten triangle
// has NaN corners and draws nothing.

// Texture cache at group 1, as every static draw binds it.
@group(1) @binding(0) var textures: binding_array<texture_2d<f32>>;
@group(1) @binding(1) var texture_sampler: sampler;

// Words of a triangle's corners and of its record, as `grass/cards.wgsl` writes them.
const CARD_VERTEX_WORDS: u32 = 9u;
const CARD_TRIANGLE_WORDS: u32 = 4u;

struct CardVarying {
  @builtin(position) clip: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) @interpolate(flat) model: u32,
};

@vertex
fn vs_card_shadow(@builtin(vertex_index) index: u32) -> CardVarying {
  let triangle: u32 = index / 3u;
  let corner: u32 = index % 3u;
  let at: u32 = triangle * CARD_VERTEX_WORDS + corner * 3u;
  let position: vec3<f32> = vec3<f32>(bitcast<f32>(card_vertices[at]), bitcast<f32>(card_vertices[at + 1u]),
    bitcast<f32>(card_vertices[at + 2u]));
  let record: u32 = triangle * CARD_TRIANGLE_WORDS;
  var out: CardVarying;

  out.uv = unpack2x16float(card_triangles[record + 1u + corner]);
  out.model = card_triangles[record] & 0xffffu;
  // NaN is tested by its bits, since a compiler may assume a float is a number.
  let is_none: bool = (card_vertices[at] & 0x7fffffffu) > 0x7f800000u;

  out.clip = select(camera.view_projection * vec4<f32>(position, 1.0), vec4<f32>(0.0, 0.0, -1.0, 1.0), is_none);

  return out;
}

// Coarsest mip the cutout is read at. A cascade's texel spans many of the texture's, and the matching level blurs the
// alpha into blobs two or three times the tuft.
const CARD_SHADOW_LEVEL_MOST: f32 = 1.0;

@fragment
fn fs_card_shadow(in: CardVarying) {
  let model: GrassModel = models[in.model];
  let size: vec2<f32> = vec2<f32>(textureDimensions(textures[model.texture]));
  let dx: vec2<f32> = dpdx(in.uv) * size;
  let dy: vec2<f32> = dpdy(in.uv) * size;
  let level: f32 = min(0.5 * log2(max(max(dot(dx, dx), dot(dy, dy)), 1e-8)), CARD_SHADOW_LEVEL_MOST);
  let base: vec4<f32> = textureSampleLevel(textures[model.texture], texture_sampler, in.uv, level);

  if (base.a < model.alpha_reference) {
    discard;
  }
}
