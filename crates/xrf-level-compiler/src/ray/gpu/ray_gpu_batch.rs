use crate::ray::gpu::ray_gpu_packet::RayGpuPacket;
use crate::ray::gpu::ray_gpu_plan::RayGpuPlan;
use crate::ray::gpu::ray_gpu_scene::RayGpuScene;
use crate::ray::gpu::ray_gpu_single::RayGpuSingle;
use crate::ray::gpu::ray_gpu_tracer::RayGpuTracer;
use crate::ray::ray_group::RayGroup;

/// Rays of several plans for one GPU dispatch: origins, packets and single rays, numbered plan after plan.
#[derive(Default)]
pub(crate) struct RayGpuBatch {
  pub(crate) packets: Vec<RayGpuPacket>,
  /// Ray origin of each point, padded for the shader.
  pub(crate) origins: Vec<[f32; 4]>,
  pub(crate) singles: Vec<RayGpuSingle>,
  pub(crate) ray_count: usize,
}

impl RayGpuBatch {
  /// Number of rays at which a batch is full.
  const FULL_RAYS: usize = 1 << 23;

  /// Most packets in a batch: half a dispatch's workgroups, leaving room for one more plan.
  const FULL_PACKETS: usize = RayGpuScene::MOST_WORKGROUPS / 2;

  /// Adds the rays of `plan`, none skipping a face, and returns the number of the first.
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

  /// Returns whether the batch must be traced before it takes `plan` ([`Self::is_full`]).
  pub(crate) fn is_full_for(&self, plan: &impl RayGpuPlan) -> bool {
    let packets: usize = plan.get_groups().iter().filter(|group| group.is_packet()).count();

    self.is_full(packets, plan.get_groups().len() - packets)
  }

  /// Returns whether the batch must be traced before it takes `next_packets` packets and `next_singles` single rays.
  ///
  /// That is when they would not fit a dispatch, or the batch already holds enough rays.
  pub(crate) fn is_full(&self, next_packets: usize, next_singles: usize) -> bool {
    self.packets.len() + next_packets > Self::FULL_PACKETS
      || self.singles.len() + next_singles > RayGpuTracer::MOST_SINGLES
      || self.ray_count >= Self::FULL_RAYS
  }
}
