#import "common/camera"

// Draws the wires and icons of the level objects' helpers into a pick's one texel, through a camera narrowed to it. A
// wire is a quad a few window pixels wide, since one pixel is too thin to click, and an icon is its square. Helpers
// draw after the scene's clusters and over them, so a click picks a helper through whatever stands in front.

// Window pixels around a wire, past its ends included, that still pick it.
const HELPER_PICK_REACH: f32 = 4.0;

// Device coordinate units per window pixel: the narrowed view spans one pixel.
const PICK_UNITS_PER_PIXEL: f32 = 2.0;

// Least `w` of a wire's end; a nearer end is clipped here, which avoids dividing by a `w` at or behind the eye.
const HELPER_PICK_NEAR: f32 = 1e-4;

// First word of the pick texel for a helper; the static pass writes 1 for a cluster and 2 for an impostor.
const PICKED_HELPER: u32 = 3u;

struct HelperPickVarying {
  @builtin(position) clip: vec4<f32>,
  @location(0) @interpolate(flat) object: u32,
};

// Emits the six vertices of the quad around a wire, one wire per instance, collapsed when the wire is wholly behind the
// eye.
@vertex
fn vs_helper_pick(
  @builtin(vertex_index) index: u32,
  @location(0) start: vec3<f32>,
  @location(1) object: u32,
  @location(2) end: vec3<f32>,
) -> HelperPickVarying {
  var out: HelperPickVarying;
  var a: vec4<f32> = camera.view_projection * vec4<f32>(start, 1.0);
  var b: vec4<f32> = camera.view_projection * vec4<f32>(end, 1.0);

  out.object = object;

  if (a.w < HELPER_PICK_NEAR && b.w < HELPER_PICK_NEAR) {
    out.clip = vec4<f32>(0.0, 0.0, 0.0, 1.0);

    return out;
  }

  if (a.w < HELPER_PICK_NEAR) {
    a = mix(a, b, (HELPER_PICK_NEAR - a.w) / (b.w - a.w));
  }

  if (b.w < HELPER_PICK_NEAR) {
    b = mix(b, a, (HELPER_PICK_NEAR - b.w) / (a.w - b.w));
  }

  let ends: array<vec3<f32>, 2> = array<vec3<f32>, 2>(a.xyz / a.w, b.xyz / b.w);
  let span: vec2<f32> = ends[1].xy - ends[0].xy;
  let along: vec2<f32> = select(vec2<f32>(1.0, 0.0), normalize(span), length(span) > 1e-6);
  let across: vec2<f32> = vec2<f32>(-along.y, along.x);
  let reach: f32 = HELPER_PICK_REACH * PICK_UNITS_PER_PIXEL;
  // Corners of the quad: the wire's end, and the side of the wire.
  var corners: array<vec2<f32>, 6> = array<vec2<f32>, 6>(
    vec2<f32>(0.0, -1.0), vec2<f32>(1.0, -1.0), vec2<f32>(1.0, 1.0),
    vec2<f32>(0.0, -1.0), vec2<f32>(1.0, 1.0), vec2<f32>(0.0, 1.0),
  );
  let corner: vec2<f32> = corners[index];
  let at: vec3<f32> = select(ends[0], ends[1], corner.x > 0.5);
  let outward: f32 = select(-1.0, 1.0, corner.x > 0.5);

  out.clip = vec4<f32>(at.xy + across * corner.y * reach + along * outward * reach, at.z, 1.0);

  return out;
}

// Side of an icon's pick square in window pixels: most of the icon `frame/overlay` draws (`HELPER_ICON_SIZE`), without
// its clear corners.
const HELPER_ICON_PICK_SIZE: f32 = 32.0;

// Emits the six vertices of an icon's square around its point, one icon per instance, collapsed behind the eye.
@vertex
fn vs_helper_icon_pick(
  @builtin(vertex_index) index: u32,
  @location(0) position: vec3<f32>,
  @location(1) object: u32,
) -> HelperPickVarying {
  var corners: array<vec2<f32>, 6> = array<vec2<f32>, 6>(
    vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, -1.0), vec2<f32>(1.0, 1.0),
    vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, 1.0), vec2<f32>(-1.0, 1.0),
  );
  let center: vec4<f32> = camera.view_projection * vec4<f32>(position, 1.0);
  var out: HelperPickVarying;

  out.object = object;

  if (center.w < HELPER_PICK_NEAR) {
    out.clip = vec4<f32>(0.0, 0.0, 0.0, 1.0);

    return out;
  }

  let reach: f32 = HELPER_ICON_PICK_SIZE * 0.5 * PICK_UNITS_PER_PIXEL;

  out.clip = vec4<f32>(center.xy / center.w + corners[index] * reach, center.z / center.w, 1.0);

  return out;
}

@fragment
fn fs_helper_pick(in: HelperPickVarying) -> @location(0) vec4<u32> {
  return vec4<u32>(PICKED_HELPER, in.object, 0u, bitcast<u32>(in.clip.z));
}
