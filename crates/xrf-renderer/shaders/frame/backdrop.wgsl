#import "common/fullscreen"

// Backdrop of the page around the viewports: each box in its colour, outermost first, with the gradient over the planes
// that carry it, as CSS `linear-gradient(angle, from, to)` paints over a background colour.

// Two gradient stops premultiplied by alpha, the gradient's box and line, then the planes (`BackdropUniform`).
#import "generated/structs"

// Number of planes, `BackdropUniform::PLANES`.
const BACKDROP_PLANES: u32 = 4u;

@group(0) @binding(0) var<uniform> backdrop: Backdrop;

// Returns the coverage from 0 to 1 of the pixel at `at` by a box with corners rounded by `radii` (top left, top right,
// bottom right, bottom left), eased over one pixel at the edge.
fn get_coverage(at: vec2<f32>, area: vec4<f32>, radii: vec4<f32>) -> f32 {
  if (any(area.zw <= vec2<f32>(0.0))) {
    return 0.0;
  }

  let half: vec2<f32> = area.zw * 0.5;
  let offset: vec2<f32> = at - area.xy - half;
  // The window's `y` grows down, so a positive offset is the bottom half.
  let side: vec2<f32> = select(radii.xw, radii.yz, offset.x > 0.0);
  let corner: f32 = min(select(side.x, side.y, offset.y > 0.0), min(half.x, half.y));
  let outside: vec2<f32> = abs(offset) - half + corner;
  let distance: f32 = length(max(outside, vec2<f32>(0.0))) + min(max(outside.x, outside.y), 0.0) - corner;

  return clamp(0.5 - distance, 0.0, 1.0);
}

fn get_painted(index: u32, gradient: vec4<f32>) -> vec3<f32> {
  let color: vec4<f32> = backdrop.colors[index];

  return select(color.rgb, color.rgb * (1.0 - gradient.a) + gradient.rgb, color.w > 0.0);
}

@fragment
fn fs_backdrop(in: FullscreenVarying) -> @location(0) vec4<f32> {
  let at: vec2<f32> = in.clip.xy;
  let rect: vec4<f32> = backdrop.rect;
  let along: f32 = dot(at - (rect.xy + rect.zw * 0.5), backdrop.line.xy) / max(backdrop.line.z, 1.0);
  let gradient: vec4<f32> = mix(backdrop.first, backdrop.last, clamp(along + 0.5, 0.0, 1.0));
  var color: vec3<f32> = get_painted(0u, gradient);

  for (var index: u32 = 1u; index < BACKDROP_PLANES; index++) {
    color = mix(color, get_painted(index, gradient), get_coverage(at, backdrop.boxes[index], backdrop.radii[index]));
  }

  // The page's colours are sRGB, and the window stores them as given.
  return vec4<f32>(color, 1.0);
}
