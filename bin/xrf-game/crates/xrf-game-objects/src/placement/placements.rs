use xrf_collections::{BTreeMap, HashMap};
use xrf_error::{XrfError, XrfResult};

use crate::placement::placement::Placement;
use crate::placement::placement_key::PlacementKey;
use crate::placement::story_id::StoryId;

/// Placements of a world in the order of their keys, which numbers a new game's objects whatever order they were added
/// in. No two share a key or a story id.
#[derive(Debug, Default)]
pub struct Placements {
  placements: BTreeMap<PlacementKey, Placement>,
  /// Key of the placement of each story id.
  story_ids: HashMap<StoryId, PlacementKey>,
}

impl Placements {
  /// Adds `placement` at its key.
  ///
  /// # Errors
  ///
  /// Returns an error naming both objects when another placement has the same key or story id.
  pub fn add(&mut self, placement: Placement) -> XrfResult {
    if let Some(other) = self.placements.get(&placement.key) {
      return Err(Self::refuse(other, &placement, &format!("the key '{}'", placement.key)));
    }

    if let Some(story_id) = &placement.story_id {
      if let Some(other) = self.story_ids.get(story_id).and_then(|key| self.placements.get(key)) {
        return Err(Self::refuse(other, &placement, &format!("the story id '{story_id}'")));
      }

      self.story_ids.insert(story_id.clone(), placement.key.clone());
    }

    self.placements.insert(placement.key.clone(), placement);

    Ok(())
  }

  /// Returns the placements in the order of their keys.
  pub fn iter(&self) -> impl Iterator<Item = &Placement> {
    self.placements.values()
  }

  pub fn len(&self) -> usize {
    self.placements.len()
  }

  pub fn is_empty(&self) -> bool {
    self.placements.is_empty()
  }

  /// Returns the error of `placement`, which shares `name` with `other`.
  fn refuse(other: &Placement, placement: &Placement, name: &str) -> XrfError {
    XrfError::invalid(format!(
      "Placed objects '{}' and '{}' share {name}",
      other.name, placement.name
    ))
  }
}
