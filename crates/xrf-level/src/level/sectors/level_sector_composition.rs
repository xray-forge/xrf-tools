use serde::{Deserialize, Serialize};
use xrf_collections::HashSet;

use crate::level::visuals::level_visual::LevelVisual;
use crate::level::visuals::level_visuals_chunk::LevelVisualsChunk;

/// Visuals one sector reaches from its root, and the broken links met on the way.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSectorComposition {
  /// Reached visuals that draw geometry, by index in the run, without repeats.
  pub drawables: Vec<u32>,
  /// Reached visuals that draw nothing themselves, usually the root among them.
  pub hierarchies: Vec<u32>,
  /// Reached ids of no visual, which the engine would pass to `getVisual` unchecked.
  pub unknown: Vec<u32>,
  /// Ids reached more than once, so the links are not a tree.
  pub revisited: Vec<u32>,
}

impl LevelSectorComposition {
  /// Walks a sector's root visual and records everything it reaches.
  pub fn of(visuals: &LevelVisualsChunk, root: u32) -> Self {
    let mut composition: Self = Self::default();
    let mut seen: HashSet<u32> = HashSet::default();
    let mut pending: Vec<u32> = vec![root];

    while let Some(index) = pending.pop() {
      if !seen.insert(index) {
        composition.revisited.push(index);

        continue;
      }

      let Some(visual) = visuals.visuals.get(index as usize) else {
        composition.unknown.push(index);

        continue;
      };

      if visual.is_drawable() {
        composition.drawables.push(index);
      } else {
        composition.hierarchies.push(index);
      }

      pending.extend(Self::children_of(visual));
    }

    composition.drawables.sort_unstable();
    composition.hierarchies.sort_unstable();
    composition.revisited.sort_unstable();
    composition.unknown.sort_unstable();

    composition
  }

  /// Returns the number of ids the walk reached, unknown ones included.
  pub fn count_reached(&self) -> usize {
    self.drawables.len() + self.hierarchies.len() + self.unknown.len()
  }

  /// Returns whether every id the walk reached is a visual the level holds.
  pub const fn is_resolved(&self) -> bool {
    self.unknown.is_empty()
  }

  /// Returns the children of a visual, which a drawable one may have too.
  fn children_of(visual: &LevelVisual) -> &[u32] {
    &visual.children
  }
}
