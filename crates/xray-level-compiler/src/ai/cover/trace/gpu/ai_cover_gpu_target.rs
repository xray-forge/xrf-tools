use crate::ai::cover::trace::ai_cover_aim::AiCoverAim;

/// Aim of a corner node at one target, shared by the rays of both heights; `Aim` in `cover_rays.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct AiCoverGpuTarget {
  direction: [f32; 3],
  range: f32,
}

impl From<&AiCoverAim> for AiCoverGpuTarget {
  fn from(aim: &AiCoverAim) -> Self {
    Self {
      direction: [aim.direction.x, aim.direction.y, aim.direction.z],
      range: aim.range,
    }
  }
}
