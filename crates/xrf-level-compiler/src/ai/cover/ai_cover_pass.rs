use xrf_error::XrfResult;
use xrf_job::{JobHandle, JobScope};

use crate::ai::ai_vertex::AiVertex;
use crate::ai::cover::ai_cover_node::AiCoverNode;
use crate::ai::cover::ai_node_covers::AiNodeCovers;
use crate::ai::cover::mix::ai_cover_corner::AiCoverCorner;
use crate::ai::cover::mix::ai_cover_mixer::AiCoverMixer;
use crate::ai::cover::trace::ai_cover_backend::AiCoverBackend;
use crate::ai::cover::trace::ai_cover_tracing::AiCoverTracing;
use crate::compile::level_compile_phases::LevelCompilePhases;
use crate::ray::ray_trace_device::RayTraceDevice;

/// xrAI's covers (`xrCover`, `xrAI/compiler_cover.cpp`), in single precision and the same order: each corner node
/// traces rays toward every node it reaches within 30 m, from a standing and a crouching height; every other node mixes
/// the covers of the corner nodes it walks straight to within 30 m, weighted by nearness.
///
/// Unlike xrAI, every ray is a full query, never first tested against the face that last blocked one, so the covers do
/// not depend on order or threads.
pub(crate) struct AiCoverPass;

impl AiCoverPass {
  /// What a job reports tracing under: the nodes at the map's corners.
  pub(crate) const PROGRESS_CORNERS: &'static str = "corner nodes";

  /// Computes every node's covers, the map's cells `cell_size` across, tracing as `rays` says, each stage timed in
  /// `phases`; returns what traced them.
  ///
  /// # Errors
  ///
  /// Returns [`xrf_error::XrfError::Cancelled`] when the job is cancelled, leaving the covers unfinished, and an error
  /// when the GPU backend cannot trace or fails. `Auto` falls back to the CPU only where the GPU does not start.
  pub(crate) fn compute(
    vertices: &mut [AiVertex],
    cell_size: f32,
    rays: &AiCoverTracing<'_>,
    job: &JobHandle,
    phases: &mut LevelCompilePhases,
  ) -> XrfResult<RayTraceDevice> {
    let nodes: Vec<AiCoverNode> = vertices.iter().map(AiCoverNode::from).collect();
    let is_corner: Vec<bool> = vertices
      .iter()
      .map(|vertex| Self::is_corner(vertices, vertex))
      .collect();
    let corners: Vec<u32> = (0..vertices.len() as u32)
      .filter(|node| is_corner[*node as usize])
      .collect();
    let scope: JobScope = job.enter(Self::PROGRESS_CORNERS, Some(corners.len() as u64));
    let backend: AiCoverBackend<'_> = phases.time("backend start", || AiCoverBackend::start(rays))?;
    let traced: Vec<AiNodeCovers> =
      phases.time("corner covers", || backend.trace_corners(&nodes, &corners, job, &scope))?;

    let mixed: Vec<Option<AiNodeCovers>> = phases.time("other covers", || {
      let corners = corners.iter().zip(&traced).map(|(node, covers)| AiCoverCorner {
        node: *node,
        covers: *covers,
      });

      AiCoverMixer::new(&nodes, corners, cell_size)?.mix_others(&is_corner, job)
    })?;

    for (node, AiNodeCovers { high, low }) in corners.iter().zip(traced) {
      vertices[*node as usize].high_cover = high;
      vertices[*node as usize].low_cover = low;
    }

    for (vertex, covers) in vertices.iter_mut().zip(mixed) {
      if let Some(AiNodeCovers { high, low }) = covers {
        vertex.high_cover = high;
        vertex.low_cover = low;
      }
    }

    Ok(backend.get_traced_on().clone())
  }

  /// `is_cover`: whether a node stands at a corner of the map, with a link missing on a side where a link
  /// across it is missing too, or where a neighbour across it reaches round to that side.
  pub(crate) fn is_corner(vertices: &[AiVertex], vertex: &AiVertex) -> bool {
    let is_linked = |link: u32| link != AiVertex::NO_LINK;
    // Whether the node's link `first` has a link `second` itself.
    let is_round = |first: usize, second: usize| {
      is_linked(vertex.links[first]) && is_linked(vertices[vertex.links[first] as usize].links[second])
    };
    let is_critical = |side: usize, one: usize, other: usize| {
      !is_linked(vertex.links[side])
        && (!is_linked(vertex.links[one])
          || !is_linked(vertex.links[other])
          || is_round(one, side)
          || is_round(other, side))
    };

    is_critical(0, 1, 3) || is_critical(2, 1, 3) || is_critical(1, 0, 2) || is_critical(3, 0, 2)
  }
}
