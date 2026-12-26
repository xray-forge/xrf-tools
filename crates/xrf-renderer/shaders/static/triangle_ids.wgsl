enable primitive_index;

#import "common/noise"
#import "static/gbuffer"

// Writes the triangle each pixel of the static G-buffer shades, for the quad overdraw debug view. It is drawn over the
// view's depth, so only the surface with the kept depth writes.
//
// An id mixes the cluster, the place and the triangle's index into a nonzero word; 0 means no triangle. Two triangles
// of one quad share a word about once in four billion pairs.
@fragment
fn fs_triangle_id(in: GBufferVarying, @builtin(primitive_index) primitive: u32) -> @location(0) u32 {
  return max(pcg3d(vec3<u32>(in.entry, primitive)).x, 1u);
}
