use xray_level::{LevelDetailsFile, LevelDetailsSlot};
use xrf_error::XrfResult;
use xrf_job::parallel::prelude::*;
use xrf_job::{JobHandle, JobScope};

use crate::detail::detail_light_request::DetailLightRequest;
use crate::detail::detail_lighting::DetailLighting;
use crate::detail::detail_slot_counts::DetailSlotCounts;
use crate::detail::detail_slot_lighter::DetailSlotLighter;
use crate::detail::detail_slot_outcome::DetailSlotOutcome;
use crate::detail::detail_slot_stage::DetailSlotStage;
use crate::detail::gpu::detail_gpu_lighting::DetailGpuLighting;
use crate::light::source::light_sources::LightSources;
use crate::ray::gpu::ray_gpu_tracer::RayGpuTracer;
use crate::ray::ray_device::RayDevice;

/// Lights a level's details as xrDO_Light does.
///
/// Every slot's bare corners are cleared. Each planted slot that touches the ray model is then lit from 15 by 15 points
/// by every light reaching it.
///
/// Every shadow ray is a full query, while xrDO_Light first tests the face that last blocked the light, so this result
/// does not depend on slot order or thread count.
pub struct DetailLighter;

impl DetailLighter {
  /// Progress label of the lighting.
  pub const PROGRESS_SLOTS: &'static str = "slots";

  /// Lights the request's details on the installed thread pool and the request's ray backend.
  ///
  /// # Errors
  ///
  /// Returns [`xrf_error::XrfError::Cancelled`] when the job is cancelled, or an error when the GPU backend cannot
  /// start or the GPU fails; `Auto` falls back to the CPU only when the GPU does not start.
  pub fn light(request: &DetailLightRequest<'_>, job: &JobHandle) -> XrfResult<DetailLighting> {
    let details: &LevelDetailsFile = request.details;
    let lights: LightSources = LightSources::from_file(request.lights);
    let lighter: DetailSlotLighter<'_> = DetailSlotLighter {
      header: &details.header,
      scene: request.scene,
      lights: &lights,
    };
    let scope: JobScope = job.enter(Self::PROGRESS_SLOTS, Some(details.slots.len() as u64));
    let device: RayDevice<RayGpuTracer> = RayDevice::start(
      request.tracing,
      request.scene,
      "the details' shadow rays",
      RayGpuTracer::new,
    )?;
    let outcomes: Vec<DetailSlotOutcome> = Self::light_on(&device, &lighter, details, job, &scope)?;
    let mut counts: DetailSlotCounts = DetailSlotCounts::default();
    let slots: Vec<[u32; LevelDetailsSlot::WORDS]> = details
      .slots
      .iter()
      .zip(&outcomes)
      .map(|(words, outcome)| {
        let cleared: [u32; LevelDetailsSlot::WORDS] = LevelDetailsSlot::with_bare_corners_cleared(*words);

        match outcome {
          DetailSlotOutcome::Unplanted => counts.unplanted += 1,
          DetailSlotOutcome::Emptied => counts.emptied += 1,
          DetailSlotOutcome::Untouched => counts.untouched += 1,
          DetailSlotOutcome::Lit(light) => {
            counts.lit += 1;

            return LevelDetailsSlot::with_light(cleared, *light);
          }
        }

        cleared
      })
      .collect();

    Ok(DetailLighting {
      details: LevelDetailsFile {
        header: details.header.clone(),
        objects: details.objects.clone(),
        slots,
      },
      counts,
      traced_on: device.get_traced_on().clone(),
    })
  }

  /// Returns every slot's outcome, tracing on `device`.
  fn light_on(
    device: &RayDevice<RayGpuTracer>,
    lighter: &DetailSlotLighter<'_>,
    details: &LevelDetailsFile,
    job: &JobHandle,
    scope: &JobScope,
  ) -> XrfResult<Vec<DetailSlotOutcome>> {
    if let Some(tracer) = device.get_gpu() {
      return DetailGpuLighting { tracer }.light(details, lighter, job, scope);
    }

    Self::light_on_cpu(lighter, details, job, scope)
  }

  /// Returns every slot's outcome, each slot lit whole on one CPU thread.
  fn light_on_cpu(
    lighter: &DetailSlotLighter<'_>,
    details: &LevelDetailsFile,
    job: &JobHandle,
    scope: &JobScope,
  ) -> XrfResult<Vec<DetailSlotOutcome>> {
    details
      .slots
      .par_iter()
      .enumerate()
      .map(|(cell, words)| {
        job.check_cancelled()?;

        let outcome: DetailSlotOutcome = match Self::plan(lighter, cell, words) {
          DetailSlotStage::Met(outcome) => outcome,
          DetailSlotStage::Planned(plan) => DetailSlotOutcome::Lit(lighter.finish(&plan, &lighter.trace(&plan))),
        };

        scope.advance();

        Ok(outcome)
      })
      .collect()
  }

  /// Returns the outcome of the slot in grid cell `cell` when it needs no rays, or else its plan.
  pub fn plan(lighter: &DetailSlotLighter<'_>, cell: usize, words: &[u32; LevelDetailsSlot::WORDS]) -> DetailSlotStage {
    if !LevelDetailsSlot::of(words).is_planted() {
      return DetailSlotStage::Met(DetailSlotOutcome::Unplanted);
    }

    let slot: LevelDetailsSlot = LevelDetailsSlot::of(&LevelDetailsSlot::with_bare_corners_cleared(*words));

    if !slot.is_planted() {
      return DetailSlotStage::Met(DetailSlotOutcome::Emptied);
    }

    lighter
      .plan(cell, &slot)
      .map_or(DetailSlotStage::Met(DetailSlotOutcome::Untouched), |plan| {
        DetailSlotStage::Planned(Box::new(plan))
      })
  }
}
