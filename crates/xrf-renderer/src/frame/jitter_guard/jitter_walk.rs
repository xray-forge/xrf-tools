use xrf_collections::{HashMap, HashSet};
use xrf_renderer_core::{GraphOwner, GraphPassKind, GraphPassReport, GraphReport};

use crate::frame::jitter_guard::JitterGuard;

/// State of the walk over a frame's passes: the view whose jitter each texture carries, and the views already resolved.
pub(super) struct JitterWalk {
  jittered: HashMap<usize, GraphOwner>,
  resolved: HashSet<GraphOwner>,
}

impl JitterWalk {
  /// Creates the state before the first pass: textures tagged `JitterGuard::JITTERED` carry the jitter of the view that
  /// declared them, and no view is resolved.
  pub(super) fn of(report: &GraphReport) -> Self {
    Self {
      jittered: report
        .textures
        .iter()
        .enumerate()
        .filter(|(_, texture)| texture.tags.contains(&JitterGuard::JITTERED))
        .map(|(index, texture)| (index, texture.owner))
        .collect(),
      resolved: HashSet::new(),
    }
  }

  /// Follows the jitter through `pass` and returns the jittered textures it reads after their view's resolve, as
  /// indices into the report's `textures`.
  ///
  /// Reads are checked before the pass's writes change the state:
  /// - Before the resolve, a pass that reads a jittered texture, or a raster pass that draws into one, makes everything
  ///   it writes jittered.
  /// - The resolve writes nothing jittered.
  /// - After the resolve, reads pass no jitter on, and a pass that overwrites a jittered texture without reading it
  ///   clears its jitter.
  pub(super) fn step(&mut self, pass: &GraphPassReport) -> Vec<usize> {
    let mut found: Vec<usize> = Vec::new();
    let mut carried: Option<GraphOwner> = None;

    for texture in &pass.reads {
      match self.jittered.get(texture) {
        Some(view) if self.resolved.contains(view) => found.push(*texture),
        Some(view) => carried = Some(*view),
        None => {}
      }
    }

    if pass.kind == GraphPassKind::Raster {
      carried = carried.or_else(|| {
        pass
          .writes
          .iter()
          .filter_map(|texture| self.jittered.get(texture))
          .find(|view| !self.resolved.contains(*view))
          .copied()
      });
    }

    if pass.tags.contains(&JitterGuard::RESOLVES) {
      self.resolved.insert(pass.owner);

      for texture in &pass.writes {
        self.jittered.remove(texture);
      }
    } else if let Some(view) = carried {
      self.jittered.extend(pass.writes.iter().map(|texture| (*texture, view)));
    } else {
      for texture in pass.writes.iter().filter(|texture| !pass.reads.contains(texture)) {
        if self
          .jittered
          .get(texture)
          .is_some_and(|view| self.resolved.contains(view))
        {
          self.jittered.remove(texture);
        }
      }
    }

    found
  }
}
