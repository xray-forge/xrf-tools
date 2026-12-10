use xrf_math::glam::{Vec2, Vec4};

use crate::feature::weather::wet::puddles::puddle_sites_uniform::PuddleSitesUniform;

/// The level's fires, by `x` and `z`, which the puddle sites keep clear of, and whether the sites are due again for
/// them.
#[derive(Debug)]
pub(crate) struct PuddleFires {
  /// Those the sites were placed clear of; none where the frame that placed them was not submitted.
  placed: Option<Vec<Vec2>>,
  is_due: bool,
}

impl PuddleFires {
  /// No fires, which sites never placed keep clear of already.
  pub(crate) fn new() -> Self {
    Self {
      placed: Some(Vec::new()),
      is_due: false,
    }
  }

  /// Takes the level's `fires` for a frame, the sites due where they are not those last placed clear of.
  pub(crate) fn offer(&mut self, fires: &[Vec2]) {
    self.is_due = self.placed.as_deref() != Some(fires);

    if self.is_due {
      self.placed = Some(fires.to_vec());
    }
  }

  /// Forgets what this frame placed, where its frame was not submitted: the next one places the sites again, whatever
  /// fires it has.
  pub(crate) fn abandon_frame(&mut self) {
    if self.is_due {
      self.is_due = false;
      self.placed = None;
    }
  }

  /// Whether the fires changed this frame, which places the sites again.
  pub(crate) fn is_due(&self) -> bool {
    self.is_due
  }

  /// Those nearest a centre, as many as the sites' uniform holds, two a vector, far off where there are fewer.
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
