use crate::detail::detail_slot_stage::DetailSlotStage;
use crate::ray::gpu::ray_gpu_batch::RayGpuBatch;

/// Planned slots waiting for their rays, with the batch and the number of each slot's first ray in it.
#[derive(Default)]
pub(crate) struct DetailGpuWaiting {
  pub(crate) batch: RayGpuBatch,
  pub(crate) stages: Vec<DetailSlotStage>,
  pub(crate) firsts: Vec<usize>,
}
