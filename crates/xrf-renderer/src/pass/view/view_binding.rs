use crate::frame::frame_encoder::FrameEncoder;
use crate::pass::view::camera_uniform::CameraUniform;

/// Camera of one viewport on the GPU: its uniform buffer and bind group.
pub(crate) struct ViewBinding {
  pub buffer: wgpu::Buffer,
  pub bind_group: wgpu::BindGroup,
}

impl ViewBinding {
  /// Creates the layout of a viewport's camera, bound at group 0 of every pass.
  pub(crate) fn create_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
      label: Some("view"),
      entries: &[wgpu::BindGroupLayoutEntry {
        binding: 0,
        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT | wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Buffer {
          ty: wgpu::BufferBindingType::Uniform,
          has_dynamic_offset: false,
          min_binding_size: None,
        },
        count: None,
      }],
    })
  }

  pub(crate) fn new(device: &wgpu::Device, layout: &wgpu::BindGroupLayout) -> Self {
    let buffer: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
      label: Some("view camera"),
      size: size_of::<CameraUniform>() as u64,
      usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
      mapped_at_creation: false,
    });
    let bind_group: wgpu::BindGroup = device.create_bind_group(&wgpu::BindGroupDescriptor {
      label: Some("view"),
      layout,
      entries: &[wgpu::BindGroupEntry {
        binding: 0,
        resource: buffer.as_entire_binding(),
      }],
    });

    Self { buffer, bind_group }
  }

  /// Writes the camera uniform through the frame's encoder, before every pass of the graph.
  pub(crate) fn write(&self, encoder: &mut FrameEncoder, uniform: &CameraUniform) {
    encoder.write_buffer(&self.buffer, 0, bytemuck::bytes_of(uniform));
  }
}
