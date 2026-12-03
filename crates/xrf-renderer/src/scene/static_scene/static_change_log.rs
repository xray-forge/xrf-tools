use std::collections::VecDeque;

use xrf_math::glam::Vec4;

/// A count of a scene's changes and the sphere in the world each of the latest stood at, which a cache drawn at an
/// earlier count asks whether anything it holds changed since.
#[derive(Default)]
pub(crate) struct StaticChangeLog {
  /// Changes so far.
  count: usize,
  /// The sphere of each change lately, the first the change after `count` was `from`; none (a negative radius) for a
  /// change standing nowhere.
  spheres: VecDeque<Vec4>,
  from: usize,
}

impl StaticChangeLog {
  /// Changes the log keeps, past which a cache drawn before them all counts as changed.
  pub(crate) const KEPT: usize = 1024;

  /// Changes so far: what a cache notes it was drawn with, and asks `is_changed_since` about.
  pub(crate) fn get_count(&self) -> usize {
    self.count
  }

  /// Whether a change since the log held `since` stands where `touches` says a sphere in the world reaches what a cache
  /// holds; anything did where the log no longer reaches back that far.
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

  /// Counts a change at `sphere`.
  pub(crate) fn note(&mut self, sphere: Vec4) {
    self.count += 1;
    self.spheres.push_back(sphere);

    if self.spheres.len() > Self::KEPT {
      self.spheres.pop_front();
      self.from += 1;
    }
  }
}
