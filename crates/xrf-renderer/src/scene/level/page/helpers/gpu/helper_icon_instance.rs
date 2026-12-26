/// Instance of a helper icon: position, atlas cell, colour with highlight, fade, and the object id a pick returns.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct HelperIconInstance {
  pub position: [f32; 3],
  /// Atlas cell, `RenderHelperIcon::get_index`.
  pub icon: u32,
  /// sRGB, then the highlight, as in `HelperVertex::color`.
  pub color: [f32; 4],
  /// Fade distance and hidden strength, as in `HelperVertex::fade`.
  pub fade: [f32; 2],
  pub object: u32,
  pub _pad: u32,
}

impl HelperIconInstance {
  /// Size in bytes.
  pub(crate) const SIZE: u64 = size_of::<Self>() as u64;

  /// Instance attributes by location: position, cell, colour, fade, object.
  pub(crate) const ATTRIBUTES: [wgpu::VertexAttribute; 5] =
    wgpu::vertex_attr_array![0 => Float32x3, 1 => Uint32, 2 => Float32x4, 3 => Float32x2, 4 => Uint32];

  /// Attributes a pick reads: position and object.
  pub(crate) const PICK_ATTRIBUTES: [wgpu::VertexAttribute; 2] = [
    wgpu::VertexAttribute {
      format: wgpu::VertexFormat::Float32x3,
      offset: 0,
      shader_location: 0,
    },
    wgpu::VertexAttribute {
      format: wgpu::VertexFormat::Uint32,
      offset: std::mem::offset_of!(Self, object) as u64,
      shader_location: 1,
    },
  ];
}
