use xrf_error::{XrfError, XrfResult};
use xrf_job::parallel::prelude::*;
use xrf_job::{JobHandle, JobScope};
use xrf_math::{Aabb, Vector3d};

use crate::ai::cover::ai_cover_node::AiCoverNode;
use crate::ai::cover::ai_node_covers::AiNodeCovers;
use crate::ai::cover::mix::ai_cover_corner::AiCoverCorner;
use crate::ai::cover::mix::ai_cover_mix_scratch::{AiCoverMixScratch, AiCoverWeight};
use crate::ai::cover::mix::ai_cover_tree::AiCoverTree;
use crate::ai::cover::mix::ai_cover_walk::AiCoverWalk;

/// Mixes the covers of the nodes standing at no corner (`compute_non_covers`, `xrAI/compiler_cover.cpp`) from the
/// corner nodes' not open both ways.
pub struct AiCoverMixer<'a> {
  nodes: &'a [AiCoverNode],
  corners: Vec<AiCoverCorner>,
  /// The corners by where they stand.
  tree: AiCoverTree,
  half_cell: f32,
}

impl<'a> AiCoverMixer<'a> {
  /// What a job reports mixing under: the other nodes.
  pub(crate) const PROGRESS_OTHERS: &'static str = "other nodes";

  /// `cover_distance`, how far a node's covers look across the ground.
  const REACH: f32 = 30.0;

  /// A cover summed over its four directions from which a node counts as open, `4 * .999f`.
  const OPEN: f32 = 4.0 * 0.999;

  /// The nodes mixed as one parallel loop, a fraction of a second on every thread: a thread waiting on other work beside
  /// the map, such as the light, may take up half of such a loop, and is back once that half is done.
  const BLOCK_NODES: usize = 1 << 13;

  /// What mixes from `corners` over `nodes`, the map's cells `cell_size` across.
  ///
  /// # Errors
  ///
  /// Returns an error for a map of no nodes.
  pub fn new(
    nodes: &'a [AiCoverNode],
    corners: impl IntoIterator<Item = AiCoverCorner>,
    cell_size: f32,
  ) -> XrfResult<Self> {
    let bounds: Aabb = Aabb::from_points(nodes.iter().map(|node| node.position))
      .ok_or_else(|| XrfError::invalid("Level AI-map holds no node to cover"))?;
    let half_cell: f32 = cell_size * 0.5;
    let corners: Vec<AiCoverCorner> = corners
      .into_iter()
      .filter(|corner| Self::sum(&corner.covers.high) < Self::OPEN || Self::sum(&corner.covers.low) < Self::OPEN)
      .collect();

    let tree: AiCoverTree = AiCoverTree::new(
      &bounds,
      half_cell,
      corners.iter().map(|corner| nodes[corner.node as usize].position),
    );

    Ok(Self {
      nodes,
      corners,
      tree,
      half_cell,
    })
  }

  /// The covers of every node `is_corner` does not name a corner, by its index; `None` for a corner.
  ///
  /// # Errors
  ///
  /// Returns [`XrfError::Cancelled`] when the job is cancelled.
  pub(crate) fn mix_others(&self, is_corner: &[bool], job: &JobHandle) -> XrfResult<Vec<Option<AiNodeCovers>>> {
    let others: usize = is_corner.iter().filter(|is_corner| !**is_corner).count();
    let scope: JobScope = job.enter(Self::PROGRESS_OTHERS, Some(others as u64));
    let mut mixed: Vec<Option<AiNodeCovers>> = Vec::with_capacity(is_corner.len());

    for first in (0..is_corner.len()).step_by(Self::BLOCK_NODES) {
      let block: Vec<Option<AiNodeCovers>> = (first..(first + Self::BLOCK_NODES).min(is_corner.len()))
        .into_par_iter()
        .map_init(AiCoverMixScratch::default, |scratch, node| {
          if is_corner[node] {
            return Ok(None);
          }

          job.check_cancelled()?;

          let covers: AiNodeCovers = self.mix(node as u32, scratch);

          scope.advance();

          Ok(Some(covers))
        })
        .collect::<XrfResult<_>>()?;

      mixed.extend(block);
    }

    Ok(mixed)
  }

  /// The covers of node `node`: those of the corners it walks straight to within reach, each weighted by one over its
  /// distance; all open where it reaches none.
  pub fn mix(&self, node: u32, scratch: &mut AiCoverMixScratch) -> AiNodeCovers {
    let AiCoverMixScratch { nearest, weights } = scratch;
    let position: &Vector3d = &self.nodes[node as usize].position;
    let mut total: f32 = 0.0;

    self.find_nearest(node, nearest);
    weights.clear();

    for corner in nearest.iter() {
      let at: u32 = self.corners[*corner as usize].node;

      if !AiCoverWalk::is_reaching(self.nodes, node, at, self.half_cell) {
        continue;
      }

      let weight: f32 = 1.0 / self.nodes[at as usize].position.distance(position);

      total += weight;
      weights.push(AiCoverWeight {
        corner: *corner,
        weight,
      });
    }

    if weights.is_empty() {
      return AiNodeCovers {
        high: [1.0; 4],
        low: [1.0; 4],
      };
    }

    let mut high: [f32; 4] = [0.0; 4];
    let mut low: [f32; 4] = [0.0; 4];

    for AiCoverWeight { corner, weight } in weights.iter() {
      let factor: f32 = weight / total;
      let covers: &AiNodeCovers = &self.corners[*corner as usize].covers;

      for direction in 0..4 {
        high[direction] += factor * covers.high[direction];
        low[direction] += factor * covers.low[direction];
      }
    }

    AiNodeCovers {
      high: high.map(|cover| cover.clamp(0.0, 1.0)),
      low: low.map(|cover| cover.clamp(0.0, 1.0)),
    }
  }

  /// The corners within reach of node `node`, by their places, in the engine's order, in place of what `found` held.
  pub fn find_nearest(&self, node: u32, found: &mut Vec<u32>) {
    self
      .tree
      .find_nearest(&self.nodes[node as usize].position, Self::REACH, found);
  }

  fn sum(covers: &[f32; 4]) -> f32 {
    covers[0] + covers[1] + covers[2] + covers[3]
  }
}
