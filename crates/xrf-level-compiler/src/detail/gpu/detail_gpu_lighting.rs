use xray_level::LevelDetailsFile;
use xrf_error::XrfResult;
use xrf_job::parallel::prelude::*;
use xrf_job::{JobHandle, JobScope};

use crate::detail::detail_lighter::DetailLighter;
use crate::detail::detail_slot_lighter::DetailSlotLighter;
use crate::detail::detail_slot_outcome::DetailSlotOutcome;
use crate::detail::detail_slot_stage::DetailSlotStage;
use crate::detail::gpu::detail_gpu_waiting::DetailGpuWaiting;
use crate::ray::gpu::ray_gpu_batch::RayGpuBatch;
use crate::ray::gpu::ray_gpu_tracer::RayGpuTracer;

/// Lights details with shadow rays traced on a GPU.
///
/// Slots are planned on CPU threads until enough rays wait, their rays traced in one dispatch, then finished on CPU
/// threads.
pub(crate) struct DetailGpuLighting<'a> {
  /// Tracer holding the lighter's ray scene.
  pub(crate) tracer: &'a RayGpuTracer,
}

impl DetailGpuLighting<'_> {
  /// Slots planned at a time, until enough rays wait.
  const PLANNED: usize = 64;

  /// Returns every slot's outcome.
  ///
  /// # Errors
  ///
  /// Returns an error when the GPU refuses a batch, or the job is cancelled.
  pub(crate) fn light(
    &self,
    details: &LevelDetailsFile,
    lighter: &DetailSlotLighter<'_>,
    job: &JobHandle,
    scope: &JobScope,
  ) -> XrfResult<Vec<DetailSlotOutcome>> {
    let slots: &[[u32; 4]] = &details.slots;
    let mut outcomes: Vec<DetailSlotOutcome> = Vec::with_capacity(slots.len());
    let mut waiting: DetailGpuWaiting = DetailGpuWaiting::default();
    let mut next: usize = 0;

    while next < slots.len() {
      job.check_cancelled()?;

      let end: usize = (next + Self::PLANNED).min(slots.len());
      let planned: Vec<DetailSlotStage> = (next..end)
        .into_par_iter()
        .map(|cell| DetailLighter::plan(lighter, cell, &slots[cell]))
        .collect();

      // Slots are added one by one, so one that would overflow the dispatch goes in the next.
      for stage in planned {
        let first: usize = match &stage {
          DetailSlotStage::Planned(plan) => {
            if !waiting.stages.is_empty() && waiting.batch.is_full_for(plan.as_ref()) {
              outcomes.extend(self.trace(&mut waiting, lighter, scope)?);
            }

            waiting.batch.push(plan.as_ref())
          }
          DetailSlotStage::Met(_) => 0,
        };

        waiting.firsts.push(first);
        waiting.stages.push(stage);
      }

      next = end;

      // Trace when no more packet or single ray fits, or the slots run out.
      if waiting.batch.is_full(1, 1) || next == slots.len() {
        outcomes.extend(self.trace(&mut waiting, lighter, scope)?);
      }
    }

    Ok(outcomes)
  }

  /// Traces the waiting slots' rays and returns their outcomes, leaving nothing waiting.
  fn trace(
    &self,
    waiting: &mut DetailGpuWaiting,
    lighter: &DetailSlotLighter<'_>,
    scope: &JobScope,
  ) -> XrfResult<Vec<DetailSlotOutcome>> {
    let batch: RayGpuBatch = std::mem::take(&mut waiting.batch);
    let transmittances: Vec<f32> = self.tracer.trace(&batch, DetailSlotLighter::get_rules())?;
    let finished: Vec<DetailSlotOutcome> = waiting
      .stages
      .par_drain(..)
      .zip(waiting.firsts.par_drain(..))
      .map(|(stage, first)| match stage {
        DetailSlotStage::Met(outcome) => outcome,
        DetailSlotStage::Planned(plan) => {
          DetailSlotOutcome::Lit(lighter.finish(&plan, &transmittances[first..first + plan.ray_count]))
        }
      })
      .collect();

    scope.advance_by(finished.len() as u64);

    Ok(finished)
  }
}
