use xrf_math::glam::{Vec2, Vec4};

use crate::feature::weather::wet::puddles::puddle_sites_uniform::PuddleSitesUniform;

/// Level's fires in `x` and `z`, which the puddle sites keep clear of, and whether they place the sites again.
#[derive(Debug)]
pub(crate) struct PuddleFires {
  /// Fires that the sites were last placed by; none when that frame was not submitted.
  placed: Option<Vec<Vec2>>,
  is_due: bool,
}

impl PuddleFires {
  /// Creates the state without fires, with nothing due.
  pub(crate) fn new() -> Self {
    Self {
      placed: Some(Vec::new()),
      is_due: false,
    }
  }

  /// Takes the level's `fires` for a frame; the sites are due when these differ from the last placed.
  pub(crate) fn offer(&mut self, fires: &[Vec2]) {
    self.is_due = self.placed.as_deref() != Some(fires);

    if self.is_due {
      self.placed = Some(fires.to_vec());
    }
  }

  /// Drops what an unsubmitted frame placed, so the next frame places the sites again with any fires.
  pub(crate) fn abandon_frame(&mut self) {
    if self.is_due {
      self.is_due = false;
      self.placed = None;
    }
  }

  /// Returns whether the fires changed this frame, which places the sites again.
  pub(crate) fn is_due(&self) -> bool {
    self.is_due
  }

  /// Returns the fires nearest to `centre`, two a vector, as many as the sites' uniform holds. Empty places hold
  /// `PuddleSitesUniform::NO_FIRE`.
  pub(crate) fn get_nearest(&self, centre: Vec2) -> [Vec4; PuddleSitesUniform::FIRE_PAIRS] {
    let mut nearest: Vec<Vec2> = self.placed.clone().unwrap_or_default();
    let mut pairs: [Vec4; PuddleSitesUniform::FIRE_PAIRS] =
      [Vec4::splat(PuddleSitesUniform::NO_FIRE); PuddleSitesUniform::FIRE_PAIRS];

    nearest.sort_by(|a, b| a.distance_squared(centre).total_cmp(&b.distance_squared(centre)));

    for (index, fire) in nearest.iter().take(PuddleSitesUniform::FIRE_PAIRS * 2).enumerate() {
      let pair: &mut Vec4 = &mut pairs[index / 2];

      if index % 2 == 0 {
        (pair.x, pair.y) = (fire.x, fire.y);
      } else {
        (pair.z, pair.w) = (fire.x, fire.y);
      }
    }

    pairs
  }
}
