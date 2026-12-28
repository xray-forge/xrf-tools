use xrf_collections::HashSet;
use xrf_error::{XrfError, XrfResult};

use crate::placement::placement::Placement;
use crate::placement::placement_key::PlacementKey;
use crate::placement::story_id::StoryId;

/// Placements of a world in the order added, which numbers a new game's objects. No two share a key or a story id.
#[derive(Debug, Default)]
pub struct Placements {
  placements: Vec<Placement>,
  keys: HashSet<PlacementKey>,
  story_ids: HashSet<StoryId>,
}

impl Placements {
  /// Adds `placement` last.
  ///
  /// # Errors
  ///
  /// Returns an error naming both objects when another placement has the same key or story id.
  pub fn add(&mut self, placement: Placement) -> XrfResult {
    if !self.keys.insert(placement.key.clone()) {
      return Err(
        self.refuse(&placement, &format!("the key '{}'", placement.key), |other| {
          other.key == placement.key
        }),
      );
    }

    if let Some(story_id) = &placement.story_id
      && !self.story_ids.insert(story_id.clone())
    {
      return Err(self.refuse(&placement, &format!("the story id '{story_id}'"), |other| {
        other.story_id == placement.story_id
      }));
    }

    self.placements.push(placement);

    Ok(())
  }

  pub fn iter(&self) -> impl Iterator<Item = &Placement> {
    self.placements.iter()
  }

  pub fn len(&self) -> usize {
    self.placements.len()
  }

  pub fn is_empty(&self) -> bool {
    self.placements.is_empty()
  }

  /// Returns the error of `placement`, which shares `name` with the one that `is_shared` finds.
  fn refuse(&self, placement: &Placement, name: &str, is_shared: impl Fn(&Placement) -> bool) -> XrfError {
    let other: &str = self
      .placements
      .iter()
      .find(|other| is_shared(other))
      .map_or("", |other| other.object.header.name.as_str());

    XrfError::invalid(format!(
      "Placed objects '{other}' and '{}' share {name}",
      placement.object.header.name
    ))
  }
}
