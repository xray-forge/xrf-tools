use xrf_renderer_core::wgpu;

use crate::ai::cover::trace::ai_cover_aim::AiCoverAim;
use crate::ai::cover::trace::gpu::ai_cover_gpu_group::AiCoverGpuGroup;
use crate::ai::cover::trace::gpu::ai_cover_gpu_target::AiCoverGpuTarget;
use crate::ray::gpu::ray_gpu_scene::RayGpuScene;

/// A batch's buffers on the GPU and the bind group over them.
#[derive(Debug)]
pub(crate) struct AiCoverGpuBuffers {
  /// How many groups they hold.
  group_capacity: usize,
  /// How many targets they hold, and the rays of each.
  target_capacity: usize,
  pub(crate) groups: wgpu::Buffer,
  pub(crate) targets: wgpu::Buffer,
  pub(crate) transmittances: wgpu::Buffer,
  pub(crate) readback: wgpu::Buffer,
  pub(crate) bind_group: wgpu::BindGroup,
}

impl AiCoverGpuBuffers {
  /// Buffers of `scene` holding `group_count` groups and `target_count` targets, with room to grow by half, bound as
  /// `layout`.
  pub(crate) fn new(
    scene: &RayGpuScene,
    layout: &wgpu::BindGroupLayout,
    group_count: usize,
    target_count: usize,
  ) -> Self {
    let group_capacity: usize = group_count + group_count / 2;
    let target_capacity: usize = target_count + target_count / 2;
    let ray_bytes: usize = target_capacity * AiCoverAim::HEIGHTS.len() * size_of::<f32>();
    let buffer = |label: &str, size: usize, usage: wgpu::BufferUsages| -> wgpu::Buffer {
      scene.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: size as u64,
        usage,
        mapped_at_creation: false,
      })
    };
    let input = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST;
    let groups: wgpu::Buffer = buffer("cover groups", group_capacity * size_of::<AiCoverGpuGroup>(), input);
    let targets: wgpu::Buffer = buffer("cover targets", target_capacity * size_of::<AiCoverGpuTarget>(), input);
    let transmittances: wgpu::Buffer = buffer(
      "cover transmittances",
      ray_bytes,
      wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
    );
    let readback: wgpu::Buffer = buffer(
      "cover transmittances read back",
      ray_bytes,
      wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
    );
    let bind_group: wgpu::BindGroup =
      scene.create_bind_group("cover rays", layout, &[&groups, &targets, &transmittances]);

    Self {
      group_capacity,
      target_capacity,
      groups,
      targets,
      transmittances,
      readback,
      bind_group,
    }
  }

  /// Whether they hold `group_count` groups and `target_count` targets.
  pub(crate) fn is_holding(&self, group_count: usize, target_count: usize) -> bool {
    self.group_capacity >= group_count && self.target_capacity >= target_count
  }
}
