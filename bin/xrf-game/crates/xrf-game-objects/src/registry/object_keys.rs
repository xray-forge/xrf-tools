use xrf_collections::BTreeMap;
use xrf_game_serialization::StateSerialize;

use crate::id::id_map::IdMap;
use crate::id::object_id::ObjectId;
use crate::placement::placement_key::PlacementKey;
use crate::placement::story_id::StoryId;
use crate::record::object_record::ObjectRecord;

/// Objects by the names their records hold: the placement key and the story id. The two are kept apart, because one
/// text may be the key of one object and the story id of another.
#[derive(Clone, Debug, Default, PartialEq, StateSerialize)]
pub(crate) struct ObjectKeys {
  placements: BTreeMap<PlacementKey, ObjectId>,
  story_ids: BTreeMap<StoryId, ObjectId>,
}

impl ObjectKeys {
  /// Creates the index of `records`.
  pub(crate) fn of_records(records: &IdMap<ObjectRecord>) -> Self {
    let mut keys: Self = Self::default();

    for (id, record) in records.iter() {
      keys.add(id, record);
    }

    keys
  }

  /// Returns whether an object already has a name of `record`.
  pub(crate) fn is_taken(&self, record: &ObjectRecord) -> bool {
    record
      .placement
      .as_ref()
      .is_some_and(|key| self.placements.contains_key(key))
      || record
        .story_id
        .as_ref()
        .is_some_and(|story_id| self.story_ids.contains_key(story_id))
  }

  /// Adds the names of `record` for `id`.
  pub(crate) fn add(&mut self, id: ObjectId, record: &ObjectRecord) {
    if let Some(key) = &record.placement {
      self.placements.insert(key.clone(), id);
    }

    if let Some(story_id) = &record.story_id {
      self.story_ids.insert(story_id.clone(), id);
    }
  }

  /// Adds the name `story_id` for `id`; `false` when an object already has it.
  pub(crate) fn add_story_id(&mut self, id: ObjectId, story_id: &StoryId) -> bool {
    if self.story_ids.contains_key(story_id) {
      return false;
    }

    self.story_ids.insert(story_id.clone(), id);

    true
  }

  /// Removes the names of `record`.
  pub(crate) fn remove(&mut self, record: &ObjectRecord) {
    if let Some(key) = &record.placement {
      self.placements.remove(key);
    }

    if let Some(story_id) = &record.story_id {
      self.story_ids.remove(story_id);
    }
  }

  pub(crate) fn find_placement(&self, key: &str) -> Option<ObjectId> {
    self.placements.get(key).copied()
  }

  pub(crate) fn find_story_id(&self, story_id: &str) -> Option<ObjectId> {
    self.story_ids.get(story_id).copied()
  }
}
