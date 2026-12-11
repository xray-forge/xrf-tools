enable primitive_index;

#import "common/noise"
#import "static/gbuffer"

// The triangle each pixel of the static scene's G-buffer shades, for the quad overdraw's debug view: drawn over the
// view's depth as the G-buffer shades, where a surface's depth is the one kept, so each pixel names the one triangle
// shading it. A triangle is its cluster, its place and its index within the instance, mixed into a word other than
// nought, which stands for none; two triangles of one quad share a word about once in four billion pairs.
@fragment
fn fs_triangle_id(in: GBufferVarying, @builtin(primitive_index) primitive: u32) -> @location(0) u32 {
  return max(pcg3d(vec3<u32>(in.entry, primitive)).x, 1u);
}
