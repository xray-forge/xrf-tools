use crate::ray::gpu::ray_gpu_packet::RayGpuPacket;
use crate::ray::gpu::ray_gpu_plan::RayGpuPlan;
use crate::ray::gpu::ray_gpu_scene::RayGpuScene;
use crate::ray::gpu::ray_gpu_single::RayGpuSingle;
use crate::ray::gpu::ray_gpu_tracer::RayGpuTracer;
use crate::ray::ray_group::RayGroup;

/// The rays of several plans as the GPU makes and traces them: origins, packets and single rays, every ray numbered in
/// one run, plan after plan.
#[derive(Default)]
pub(crate) struct RayGpuBatch {
  pub(crate) packets: Vec<RayGpuPacket>,
  /// Where each point's rays start, padded as the shader reads it.
  pub(crate) origins: Vec<[f32; 4]>,
  pub(crate) singles: Vec<RayGpuSingle>,
  pub(crate) ray_count: usize,
}

impl RayGpuBatch {
  /// Rays from which a batch is traced, unless its plans run out first.
  const FULL_RAYS: usize = 1 << 23;

  /// Packets a batch holds at most: a dispatch's workgroups, less room for one more plan's.
  const FULL_PACKETS: usize = RayGpuScene::MOST_WORKGROUPS / 2;

  /// Adds `plan`'s rays, none passing a face, and returns its first ray's number.
  pub(crate) fn push(&mut self, plan: &impl RayGpuPlan) -> usize {
    let first_ray: usize = self.ray_count;
    let first_origin: u32 = self.origins.len() as u32;

    self
      .origins
      .extend(plan.get_origins().map(|origin| origin.extend(0.0).to_array()));

    for group in plan.get_groups() {
      match group {
        RayGroup::Directional {
          toward,
          lift,
          range,
          facing,
          first,
        } => self.packets.push(RayGpuPacket::new(
          *toward,
          *lift,
          *range,
          *facing,
          first_origin,
          (first_ray + *first as usize) as u32,
        )),
        RayGroup::Single { ray, index } => self.singles.push(RayGpuSingle::new(
          ray,
          (first_ray + *index as usize) as u32,
          RayGpuScene::NO_SKIP,
        )),
      }
    }

    self.ray_count += plan.get_ray_count();

    first_ray
  }

  /// Whether the batch is to be traced before it takes `plan`, as [`Self::is_full`] answers for the plan's packets and
  /// single rays.
  pub(crate) fn is_full_for(&self, plan: &impl RayGpuPlan) -> bool {
    let packets: usize = plan.get_groups().iter().filter(|group| group.is_packet()).count();

    self.is_full(packets, plan.get_groups().len() - packets)
  }

  /// Whether the batch is to be traced before it takes `next_packets` more packets and `next_singles` more single
  /// rays: it would hold more packets or single rays than a dispatch takes, or holds enough rays already.
  pub(crate) fn is_full(&self, next_packets: usize, next_singles: usize) -> bool {
    self.packets.len() + next_packets > Self::FULL_PACKETS
      || self.singles.len() + next_singles > RayGpuTracer::MOST_SINGLES
      || self.ray_count >= Self::FULL_RAYS
  }
}
