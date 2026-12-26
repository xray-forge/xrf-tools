// Window UI overlay: a host's own interface, such as a developer tool's console, drawn over the whole window as
// clipped, textured, coloured triangles in device pixels.

// Size of the window in device pixels. It is a struct because the HLSL backend accepts immediates only as one.
struct UiOverlayWindow {
  size: vec2<f32>,
}

var<immediate> window: UiOverlayWindow;

@group(0) @binding(0) var ui_overlay_texture: texture_2d<f32>;
@group(0) @binding(1) var ui_overlay_sampler: sampler;

struct UiOverlayVertex {
  @location(0) position: vec2<f32>,
  @location(1) uv: vec2<f32>,
  // Premultiplied, display encoded, 8 bits per channel.
  @location(2) color: vec4<f32>,
}

struct UiOverlayVarying {
  @builtin(position) clip: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) color: vec4<f32>,
}

@vertex
fn vs_ui_overlay(vertex: UiOverlayVertex) -> UiOverlayVarying {
  // Device pixels from the top left to clip space, whose `y` points up.
  let ndc: vec2<f32> = vertex.position / window.size * vec2<f32>(2.0, -2.0) + vec2<f32>(-1.0, 1.0);

  return UiOverlayVarying(vec4<f32>(ndc, 0.0, 1.0), vertex.uv, vertex.color);
}

@fragment
fn fs_ui_overlay(in: UiOverlayVarying) -> @location(0) vec4<f32> {
  // The swapchain is not sRGB, so colours and texels blend display encoded, as the overlay's producer shades them.
  return in.color * textureSample(ui_overlay_texture, ui_overlay_sampler, in.uv);
}
