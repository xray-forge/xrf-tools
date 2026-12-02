use bytemuck::{Pod, Zeroable};

/// UI overlay mesh vertex as the GPU reads it: position in device pixels from the window's top left, texture
/// coordinate, and premultiplied display-encoded colour. The swapchain is not sRGB, so colours show as written.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct RenderUiOverlayVertex {
  pub position: [f32; 2],
  pub uv: [f32; 2],
  pub color: [u8; 4],
}
