use crate::ai::cover::trace::ai_cover_ray::AiCoverRay;
use crate::ai::cover::trace::ai_cover_sector::AiCoverSector;

/// Covers of a node in four directions, from a standing and a crouching height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AiNodeCovers {
  pub high: [f32; 4],
  pub low: [f32; 4],
}

impl AiNodeCovers {
  /// Returns the four covers of one height from its `rays`, summed in order.
  ///
  /// A sector's value is the mean transmittance of its rays, 0 for an empty sector.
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
