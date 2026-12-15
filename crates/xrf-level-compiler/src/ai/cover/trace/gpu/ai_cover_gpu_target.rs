use crate::ai::cover::trace::ai_cover_aim::AiCoverAim;

/// A corner node's aim at one target, the rays of both its heights, as `cover_rays.wgsl` reads it (`Aim`).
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
