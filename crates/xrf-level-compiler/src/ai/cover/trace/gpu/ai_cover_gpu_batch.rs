use xrf_job::parallel::prelude::*;
use xrf_math::Vector3d;

use crate::ai::cover::ai_cover_node::AiCoverNode;
use crate::ai::cover::ai_node_covers::AiNodeCovers;
use crate::ai::cover::trace::ai_cover_aim::AiCoverAim;
use crate::ai::cover::trace::ai_cover_ray::AiCoverRay;
use crate::ai::cover::trace::gpu::ai_cover_gpu_buffers::AiCoverGpuBuffers;
use crate::ai::cover::trace::gpu::ai_cover_gpu_group::AiCoverGpuGroup;
use crate::ai::cover::trace::gpu::ai_cover_gpu_target::AiCoverGpuTarget;
use crate::ray::gpu::ray_gpu_scene::RayGpuScene;

/// Some corner nodes' rays as the GPU traces them, its memory kept from one filling to the next. The rays are numbered
/// node after node, a node's from each height in turn, each height's in its targets' order.
#[derive(Debug, Default)]
pub(crate) struct AiCoverGpuBatch {
  /// How many targets each node has.
  counts: Vec<usize>,
  /// Every node's targets in turn.
  pub(crate) targets: Vec<AiCoverGpuTarget>,
  /// The sector each target lies in, by its place among `targets`.
  sectors: Vec<u8>,
  /// Filled up to whole rows of a dispatch.
  pub(crate) groups: Vec<AiCoverGpuGroup>,
  /// What the GPU last traced it through.
  pub(crate) buffers: Option<AiCoverGpuBuffers>,
}

/// Where one node's targets go in a batch.
struct AiCoverGpuPlace<'a> {
  targets: &'a mut [AiCoverGpuTarget],
  sectors: &'a mut [u8],
}

impl AiCoverGpuBatch {
  /// Holds the rays of the corner nodes `corners` of `nodes`, each aimed at its list of `targets`, in place of those it
  /// held, aimed on the installed pool.
  pub(crate) fn fill(&mut self, nodes: &[AiCoverNode], corners: &[u32], targets: &[Vec<u32>]) {
    xrf_profiler::scope!("cover aims");

    let count: usize = targets.iter().map(Vec::len).sum();

    self.counts.clear();
    self.counts.extend(targets.iter().map(Vec::len));
    self.targets.resize(count, AiCoverGpuTarget::default());
    self.sectors.resize(count, 0);

    let mut places: Vec<AiCoverGpuPlace<'_>> = Vec::with_capacity(targets.len());
    let mut free_targets: &mut [AiCoverGpuTarget] = &mut self.targets;
    let mut free_sectors: &mut [u8] = &mut self.sectors;

    for list in targets {
      let (targets, targets_after) = free_targets.split_at_mut(list.len());
      let (sectors, sectors_after) = free_sectors.split_at_mut(list.len());

      places.push(AiCoverGpuPlace { targets, sectors });
      free_targets = targets_after;
      free_sectors = sectors_after;
    }

    places
      .into_par_iter()
      .zip(targets)
      .zip(corners)
      .for_each(|((place, list), corner)| {
        let base: &Vector3d = &nodes[*corner as usize].position;

        for ((target, sector), other) in place.targets.iter_mut().zip(place.sectors).zip(list) {
          let aim: AiCoverAim = AiCoverAim::new(base, &nodes[*other as usize].position);

          *target = AiCoverGpuTarget::from(&aim);
          *sector = aim.sector as u8;
        }
      });

    self.fill_groups(nodes, corners);
  }

  fn fill_groups(&mut self, nodes: &[AiCoverNode], corners: &[u32]) {
    let mut first_target: usize = 0;
    let mut first_ray: usize = 0;

    self.groups.clear();

    for (corner, count) in corners.iter().zip(&self.counts) {
      let base: &Vector3d = &nodes[*corner as usize].position;

      for height in AiCoverAim::HEIGHTS {
        let origin: [f32; 3] = AiCoverAim::get_origin(base, height).to_array();

        for first in (0..*count).step_by(AiCoverGpuGroup::MOST_RAYS) {
          self.groups.push(AiCoverGpuGroup {
            origin,
            first_target: (first_target + first) as u32,
            target_count: (count - first).min(AiCoverGpuGroup::MOST_RAYS) as u32,
            first_ray: (first_ray + first) as u32,
            _pad: [0; 2],
          });
        }

        first_ray += count;
      }

      first_target += count;
    }

    if self.groups.len() > RayGpuScene::MOST_WORKGROUPS {
      self.groups.resize(
        self.groups.len().next_multiple_of(RayGpuScene::MOST_WORKGROUPS),
        AiCoverGpuGroup::default(),
      );
    }
  }

  /// How many rays the batch holds.
  pub(crate) fn get_ray_count(&self) -> usize {
    self.targets.len() * AiCoverAim::HEIGHTS.len()
  }

  /// Each node's covers from its rays' `transmittances`, by their numbers, summed on the installed pool in the order the
  /// CPU's pass sums them.
  pub(crate) fn sum(&self, transmittances: &[f32]) -> Vec<AiNodeCovers> {
    xrf_profiler::scope!("cover sums");

    let firsts: Vec<usize> = self
      .counts
      .iter()
      .scan(0, |next, count| {
        let first: usize = *next;

        *next += count;

        Some(first)
      })
      .collect();

    self
      .counts
      .par_iter()
      .zip(firsts)
      .map(|(count, first)| {
        let sectors: &[u8] = &self.sectors[first..first + count];
        let sum =
          |height: usize| {
            let first: usize = first * AiCoverAim::HEIGHTS.len() + height * count;

            AiNodeCovers::sum(sectors.iter().zip(&transmittances[first..first + count]).map(
              |(sector, transmittance)| AiCoverRay {
                sector: usize::from(*sector),
                transmittance: *transmittance,
              },
            ))
          };

        AiNodeCovers {
          high: sum(0),
          low: sum(1),
        }
      })
      .collect()
  }
}
