use xrf_renderer_contract::RenderRect;

/// Immediates of a dispatch that lays a layer over the scene (`LayerArea`): its first pixel, and the one past its last.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct DisplayBlendArea {
  first: [u32; 2],
  end: [u32; 2],
}

impl From<&RenderRect> for DisplayBlendArea {
  fn from(rect: &RenderRect) -> Self {
    let first: [u32; 2] = [rect.x.cast_unsigned(), rect.y.cast_unsigned()];

    Self {
      first,
      end: [first[0] + rect.width, first[1] + rect.height],
    }
  }
}
