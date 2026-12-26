enable primitive_index;

#import "common/noise"
#import "grass/grass"

// Writes the triangle each grass pixel shades, for the quad overdraw debug view, as `static/triangle_ids` does for the
// static scene. The tufts are replayed over the view's depth and only a matching depth writes.
//
// An id mixes the model, the sorted tuft and the triangle's index into a nonzero word. The model's top bit is set, so
// no static triangle's tuple matches one.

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
