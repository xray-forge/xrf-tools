use xrf_error::{XrfError, XrfResult};
use xrf_job::JobHandle;

use crate::ai::ai_map_compilation::AiMapCompilation;
use crate::ai::ai_map_covers::AiMapCovers;
use crate::ai::ai_map_request::AiMapRequest;
use crate::ai::ai_vertex::AiVertex;
use crate::ai::cover::ai_cover_pass::AiCoverPass;
use crate::ai::cover::trace::ai_cover_tracing::AiCoverTracing;
use crate::ray::ray_trace_device::RayTraceDevice;

/// Compiles `build.aimap` into `level.ai` as SDK 0.7's `xrAI -f` does (`xrCompiler`, `xrAI/compiler.cpp`).
///
/// Node lighting is not computed: xrAI's is dead code, and no loader reads the value.
pub struct AiMapCompiler;

impl AiMapCompiler {
  /// Compiles the AI map of `request`, on the installed thread pool and the request's ray backend.
  ///
  /// # Errors
  ///
  /// Returns an error when `build.aimap` is empty, has another version than xrAI loads or a node the format cannot
  /// hold, when full covers have no ray model, when the GPU backend fails, or when the job is cancelled
  /// ([`XrfError::Cancelled`]).
  pub fn compile(request: AiMapRequest<'_>, job: &JobHandle) -> XrfResult<AiMapCompilation> {
    let mut vertices: Vec<AiVertex> = job.in_span("nodes", || Self::load(request.aimap))?;
    let traced_on: Option<RayTraceDevice> = match request.covers {
      // xrAI's draft leaves the covers unset, which on its fresh heap means zero.
      AiMapCovers::None => None,
      AiMapCovers::Full => {
        let scene = request
          .scene
          .ok_or_else(|| XrfError::invalid("Full AI-map covers are traced against build.cform, and none was given"))?;

        Some(AiCoverPass::compute(
          &mut vertices,
          request.aimap.params.patch_size,
          &AiCoverTracing {
            scene,
            tracing: request.tracing,
          },
          job,
        )?)
      }
    };

    let saved: AiMapCompilation = job.in_span("save", || {
      Self::save(request.aimap.params.patch_size, &vertices, request.identity)
    })?;

    Ok(AiMapCompilation { traced_on, ..saved })
  }
}
