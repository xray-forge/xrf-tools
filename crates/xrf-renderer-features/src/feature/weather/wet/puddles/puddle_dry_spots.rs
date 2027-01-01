use xrf_math::glam::{Vec2, Vec4};

use crate::feature::weather::wet::puddles::puddle_sites_uniform::PuddleSitesUniform;

/// Level's dry spots in `x` and `z`, which the puddle sites keep clear of, and whether they place the sites again.
#[derive(Debug)]
pub(crate) struct PuddleDrySpots {
  /// Dry spots that the sites were last placed by; none when that frame was not submitted.
  placed: Option<Vec<Vec2>>,
  is_due: bool,
}

impl PuddleDrySpots {
  /// Creates the state without dry spots, with nothing due.
  pub(crate) fn new() -> Self {
    Self {
      placed: Some(Vec::new()),
      is_due: false,
    }
  }

  /// Takes the level's `dry_spots` for a frame; the sites are due when these differ from the last placed.
  pub(crate) fn offer(&mut self, dry_spots: &[Vec2]) {
    self.is_due = self.placed.as_deref() != Some(dry_spots);

    if self.is_due {
      self.placed = Some(dry_spots.to_vec());
    }
  }

  /// Drops what an unsubmitted frame placed, so the next frame places the sites again with any dry spots.
  pub(crate) fn abandon_frame(&mut self) {
    if self.is_due {
      self.is_due = false;
      self.placed = None;
    }
  }

  /// Returns whether the dry spots changed this frame, which places the sites again.
  pub(crate) fn is_due(&self) -> bool {
    self.is_due
  }

  /// Returns the dry spots nearest to `centre`, two a vector, as many as the sites' uniform holds. Empty places hold
  /// `PuddleSitesUniform::NO_DRY_SPOT`.
  pub(crate) fn get_nearest(&self, centre: Vec2) -> [Vec4; PuddleSitesUniform::DRY_SPOT_PAIRS] {
    let mut nearest: Vec<Vec2> = self.placed.clone().unwrap_or_default();
    let mut pairs: [Vec4; PuddleSitesUniform::DRY_SPOT_PAIRS] =
      [Vec4::splat(PuddleSitesUniform::NO_DRY_SPOT); PuddleSitesUniform::DRY_SPOT_PAIRS];

    nearest.sort_by(|a, b| a.distance_squared(centre).total_cmp(&b.distance_squared(centre)));

    for (index, spot) in nearest.iter().take(PuddleSitesUniform::DRY_SPOT_PAIRS * 2).enumerate() {
      let pair: &mut Vec4 = &mut pairs[index / 2];

      if index % 2 == 0 {
        (pair.x, pair.y) = (spot.x, spot.y);
      } else {
        (pair.z, pair.w) = (spot.x, spot.y);
      }
    }

    pairs
  }
}
