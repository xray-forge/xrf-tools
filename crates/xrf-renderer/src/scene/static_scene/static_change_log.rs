use xrf_collections::VecDeque;
use xrf_math::glam::Vec4;

/// Change count of a scene with the world sphere of each recent change, so a cache knows whether it is stale.
#[derive(Default)]
pub(crate) struct StaticChangeLog {
  /// Changes so far.
  count: usize,
  /// Spheres of the latest changes, the first being the one after `count` was `from`; a negative radius marks a change
  /// without a position.
  spheres: VecDeque<Vec4>,
  from: usize,
}

impl StaticChangeLog {
  /// Changes the log keeps; a cache older than all of them counts as changed.
  pub(crate) const KEPT: usize = 1024;

  /// Returns the changes so far, which a cache stores and passes to `is_changed_since`.
  pub(crate) fn get_count(&self) -> usize {
    self.count
  }

  /// Returns whether a change after the count `since` has a sphere that `touches` accepts. Always true when the log no
  /// longer reaches back that far.
  pub(crate) fn is_changed_since(&self, since: usize, touches: impl Fn(Vec4) -> bool) -> bool {
    if since >= self.count {
      return false;
    }

    if since < self.from {
      return true;
    }

    self
      .spheres
      .iter()
      .skip(since - self.from)
      .any(|sphere| sphere.w >= 0.0 && touches(*sphere))
  }

  /// Records a change at `sphere`.
  pub(crate) fn note(&mut self, sphere: Vec4) {
    self.count += 1;
    self.spheres.push_back(sphere);

    if self.spheres.len() > Self::KEPT {
      self.spheres.pop_front();
      self.from += 1;
    }
  }
}
