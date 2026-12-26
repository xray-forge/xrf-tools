use xrf_error::XrfResult;
use xrf_job::parallel::prelude::*;
use xrf_job::{JobHandle, JobScope};
use xrf_math::Vector3d;

use crate::ai::cover::ai_cover_node::AiCoverNode;
use crate::ai::cover::ai_node_covers::AiNodeCovers;
use crate::ai::cover::trace::ai_cover_aim::AiCoverAim;
use crate::ai::cover::trace::ai_cover_query::AiCoverQuery;
use crate::ai::cover::trace::ai_cover_ray::AiCoverRay;
use crate::ai::cover::trace::ai_cover_tracing::AiCoverTracing;
use crate::ai::cover::trace::gpu::ai_cover_gpu::AiCoverGpu;
use crate::ray::ray_device::RayDevice;
use crate::ray::ray_rules::RayRules;
use crate::ray::ray_scene::RayScene;
use crate::ray::ray_trace_device::RayTraceDevice;

/// Tracer of the corner nodes' rays ([`RayRules::COVERS`]): the CPU node by node, or a GPU in batches (`AiCoverGpu`).
pub(crate) struct AiCoverBackend<'a> {
  scene: RayScene<'a>,
  device: RayDevice<AiCoverGpu>,
}

impl<'a> AiCoverBackend<'a> {
  /// Starts the backend `rays` names, falling back to the CPU under `Auto` when the GPU does not start.
  ///
  /// # Errors
  ///
  /// Returns an error for the GPU backend when no GPU traces rays, or the GPU refuses the ray model or the cover
  /// shader.
  pub(crate) fn start(rays: &AiCoverTracing<'a>) -> XrfResult<Self> {
    let what: &str = "the AI map's cover rays";

    Ok(Self {
      scene: rays.scene,
      device: RayDevice::start(rays.tracing, rays.scene, what, AiCoverGpu::new)?,
    })
  }

  /// Returns the tracing device, for reports.
  pub(crate) fn get_traced_on(&self) -> &RayTraceDevice {
    self.device.get_traced_on()
  }

  /// Returns the covers of `corners` in their order, counting each to `scope`.
  ///
  /// # Errors
  ///
  /// Returns an error when the GPU refuses a batch, or `job` is cancelled.
  pub(crate) fn trace_corners(
    &self,
    nodes: &[AiCoverNode],
    corners: &[u32],
    job: &JobHandle,
    scope: &JobScope,
  ) -> XrfResult<Vec<AiNodeCovers>> {
    if let Some(gpu) = self.device.get_gpu() {
      return gpu.trace_corners(nodes, corners, job, scope);
    }

    let RayScene { tracer, shadows } = self.scene;

    corners
      .par_iter()
      .map_init(
        || AiCoverQuery::new(nodes.len()),
        |query, node| {
          job.check_cancelled()?;
          query.perform(nodes, *node);

          let base: &Vector3d = &nodes[*node as usize].position;
          let trace = |height: f32| {
            AiNodeCovers::sum(query.list.iter().filter(|other| **other != *node).map(|other| {
              let aim: AiCoverAim = AiCoverAim::new(base, &nodes[*other as usize].position);

              AiCoverRay {
                sector: aim.sector,
                transmittance: RayRules::COVERS
                  .trace(tracer, &aim.get_ray(base, height), |hit| shadows.get_opacity(hit))
                  .transmittance,
              }
            }))
          };
          let covers: AiNodeCovers = AiNodeCovers {
            high: trace(AiCoverAim::HEIGHTS[0]),
            low: trace(AiCoverAim::HEIGHTS[1]),
          };

          scope.advance();

          Ok(covers)
        },
      )
      .collect()
  }
}
