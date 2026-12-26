use bytemuck::{Pod, Zeroable};

/// Vertex of a UI overlay mesh, in the GPU's layout.
///
/// It holds a position in device pixels from the window's top left, a texture coordinate, and a display-encoded colour
/// with premultiplied alpha. The swapchain is not sRGB, so colours show as written.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct RenderUiOverlayVertex {
  pub position: [f32; 2],
  pub uv: [f32; 2],
  pub color: [u8; 4],
}
