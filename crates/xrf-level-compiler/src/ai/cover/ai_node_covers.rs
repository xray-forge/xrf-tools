use crate::ai::cover::trace::ai_cover_ray::AiCoverRay;
use crate::ai::cover::trace::ai_cover_sector::AiCoverSector;

/// One node's covers in its four directions, from a standing eye and a crouching one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AiNodeCovers {
  pub high: [f32; 4],
  pub low: [f32; 4],
}

impl AiNodeCovers {
  /// One height's four covers from its `rays`, in the order they were aimed: each
  /// sector's share passed, an empty sector 0.
  pub(crate) fn sum(rays: impl Iterator<Item = AiCoverRay>) -> [f32; 4] {
    let mut total: [f32; 8] = [0.0; 8];
    let mut passed: [f32; 8] = [0.0; 8];

    for AiCoverRay { sector, transmittance } in rays {
      total[sector] += 1.0;
      passed[sector] += transmittance;
    }

    let values: [f32; 8] = std::array::from_fn(|sector| {
      if total[sector] == 0.0 {
        0.0
      } else {
        (passed[sector] / total[sector]).clamp(0.0, 1.0)
      }
    });

    AiCoverSector::get_covers(&values)
  }
}
