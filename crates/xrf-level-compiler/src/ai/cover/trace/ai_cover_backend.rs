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
use crate::ray::ray_device::RayDevice;
use crate::ray::ray_rules::RayRules;
use crate::ray::ray_scene::RayScene;

/// What traces the corner nodes' rays ([`RayRules::COVERS`]): the CPU, each node whole on a thread; or a GPU
/// (`AiCoverGpu`, with the `gpu` feature), nodes in batches.
pub(crate) struct AiCoverBackend<'a> {
  scene: RayScene<'a>,
  #[cfg(feature = "gpu")]
  gpu: Option<crate::ai::cover::trace::gpu::ai_cover_gpu::AiCoverGpu>,
}

impl<'a> AiCoverBackend<'a> {
  /// The backend `rays` names, started with its ray scene where it traces on a GPU; `Auto` on the CPU where the GPU does
  /// not start.
  ///
  /// # Errors
  ///
  /// Returns an error for the GPU backend where this build has none, no GPU traces rays, or the GPU refuses the ray
  /// model or the cover shader.
  pub(crate) fn start(rays: &AiCoverTracing<'a>) -> XrfResult<Self> {
    let what: &str = "the AI map's cover rays";

    #[cfg(feature = "gpu")]
    {
      Ok(Self {
        scene: rays.scene,
        gpu: RayDevice::start_gpu(
          &rays.tracing,
          rays.scene,
          what,
          crate::ai::cover::trace::gpu::ai_cover_gpu::AiCoverGpu::new,
        )?,
      })
    }

    #[cfg(not(feature = "gpu"))]
    {
      RayDevice::start(&rays.tracing, rays.scene, what)?;

      Ok(Self { scene: rays.scene })
    }
  }

  /// The name of the GPU tracing, none for the CPU.
  pub(crate) fn get_name(&self) -> Option<String> {
    #[cfg(feature = "gpu")]
    {
      self.gpu.as_ref().map(|gpu| gpu.get_name().to_owned())
    }

    #[cfg(not(feature = "gpu"))]
    {
      None
    }
  }

  /// The covers of each of the corner nodes `corners` of `nodes`, in their order, each counted to `scope`.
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
    #[cfg(feature = "gpu")]
    if let Some(gpu) = &self.gpu {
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
