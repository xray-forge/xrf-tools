/// End of a helper wire: position, colour with highlight, fade, and the object id a pick returns.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct HelperVertex {
  pub position: [f32; 3],
  /// sRGB, then the highlight: [`Self::SELECTED`], [`Self::HOVERED`], [`Self::SOUNDING`] or zero.
  pub color: [f32; 4],
  /// Distance it has faded out by, zero for a highlighted object, then its strength behind drawn geometry.
  pub fade: [f32; 2],
  pub object: u32,
}

impl HelperVertex {
  /// Size in bytes.
  pub(crate) const SIZE: u64 = size_of::<Self>() as u64;

  /// Highlight in the colour's last channel for `fs_helper`. A sounding object still fades with distance.
  pub(crate) const SELECTED: f32 = 1.0;
  pub(crate) const HOVERED: f32 = 0.5;
  pub(crate) const SOUNDING: f32 = 0.75;

  /// Vertex attributes by location: position, colour, fade, object.
  pub(crate) const ATTRIBUTES: [wgpu::VertexAttribute; 4] =
    wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x4, 2 => Float32x2, 3 => Uint32];

  /// Attributes of a segment read as one instance: the first end's position and object, then the second end's position.
  pub(crate) const SEGMENT_ATTRIBUTES: [wgpu::VertexAttribute; 3] = [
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
    wgpu::VertexAttribute {
      format: wgpu::VertexFormat::Float32x3,
      offset: Self::SIZE,
      shader_location: 2,
    },
  ];
}
