enable primitive_index;

#import "common/noise"
#import "grass/grass"

// The triangle each pixel of the grass shades, for the quad overdraw's debug view: a model's tufts replayed over the
// view's depth, where a tuft's depth is the one kept, so each pixel the grass shows names its triangle, as
// `static/triangle_ids` names the static scene's. A triangle is its model, its sorted tuft and its index within the
// tuft, mixed into a word other than nought, the model's top bit set so no static triangle's tuple meets one.

struct GrassTriangleVarying {
  @builtin(position) @invariant clip: vec4<f32>,
  @location(0) @interpolate(flat) tuft: u32,
};

@vertex
fn vs_grass_triangle_id(@location(0) position: vec3<f32>, @builtin(instance_index) instance_index: u32)
  -> GrassTriangleVarying {
  return GrassTriangleVarying(camera.view_projection * vec4<f32>(grass_world(position, instance_index, false), 1.0),
    instance_index);
}

@fragment
fn fs_grass_triangle_id(in: GrassTriangleVarying, @builtin(primitive_index) primitive: u32) -> @location(0) u32 {
  return max(pcg3d(vec3<u32>(draw.model | 0x80000000u, in.tuft, primitive)).x, 1u);
}
