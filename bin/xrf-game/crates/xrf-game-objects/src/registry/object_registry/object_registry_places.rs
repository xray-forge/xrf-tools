use xrf_collections::BTreeSet;
use xrf_game_graph::LevelId;

use crate::id::id_map::IdMap;
use crate::id::object_id::ObjectId;
use crate::record::object_place::ObjectPlace;
use crate::record::object_record::ObjectRecord;
use crate::registry::object_registry::ObjectRegistry;
use crate::teleport::object_teleports::ObjectTeleports;
use crate::teleport::teleport_cause::TeleportCause;
use crate::teleport::teleport_kind::TeleportKind;

impl ObjectRegistry {
  /// Returns the graph level of `id`; `None` when off the graph or unknown.
  pub fn get_level(&self, id: ObjectId) -> Option<LevelId> {
    self.levels.get(id).copied()
  }

  /// Iterates objects on `level` in id order.
  pub fn get_level_objects(&self, level: LevelId) -> impl Iterator<Item = ObjectId> + '_ {
    self.on_level.get(&level).into_iter().flatten().copied()
  }

  /// Returns the object count on `level`.
  pub fn count_on_level(&self, level: LevelId) -> usize {
    self.on_level.get(&level).map_or(0, BTreeSet::len)
  }

  /// Returns the place of `id`, for partial updates (`ObjectPlace { position, ..place }`); `None` when unknown.
  pub fn get_place(&self, id: ObjectId) -> Option<ObjectPlace> {
    let record: &ObjectRecord = self.records.get(id)?;

    Some(ObjectPlace {
      position: record.position,
      direction: record.direction,
      level: self.get_level(id),
      game_vertex: record.game_vertex,
    })
  }

  /// Moves `id` to `place` along a path, so presentation may interpolate; `false` when unknown.
  ///
  /// Moving the first member of a squad also moves the squad, which keeps its own level. No teleport is counted.
  pub fn move_to(&mut self, id: ObjectId, place: ObjectPlace) -> bool {
    if !self.write_place(id, place) {
      return false;
    }

    if let Some(group) = self.find_led_group(id) {
      self.write_group_place(group, place);
    }

    true
  }

  /// Teleports `id` to `place` without a path; `false`, counting nothing, when unknown.
  ///
  /// The teleport is counted with the kind `cause` gives for the distance. Teleporting the first member of a squad also
  /// teleports the squad, which keeps its own level and counts the same kind.
  pub fn teleport_to(&mut self, id: ObjectId, place: ObjectPlace, cause: TeleportCause) -> bool {
    let Some(from) = self.records.get(id).map(|record| record.position) else {
      return false;
    };
    let kind: TeleportKind = cause.get_kind(from.distance(place.position));

    self.write_place(id, place);
    self.count_teleport(id, kind);

    if let Some(group) = self.find_led_group(id) {
      self.write_group_place(group, place);
      self.count_teleport(group, kind);
    }

    true
  }

  /// Returns the teleports of `id` since its creation or insertion; zero when never teleported or unknown.
  pub fn get_teleports(&self, id: ObjectId) -> ObjectTeleports {
    ObjectTeleports {
      count: self.teleports.get(id).copied().unwrap_or(0),
      cuts: self.cuts.get(id).copied().unwrap_or(0),
    }
  }

  /// Writes `place` to squad `group`, keeping its own level. A squad on no level gets no vertex.
  fn write_group_place(&mut self, group: ObjectId, place: ObjectPlace) {
    let level: Option<LevelId> = self.get_level(group);

    self.write_place(
      group,
      ObjectPlace {
        level,
        game_vertex: level.and(place.game_vertex),
        ..place
      },
    );
  }

  /// Counts a teleport of `id`, and a cut when `kind` is one.
  fn count_teleport(&mut self, id: ObjectId, kind: TeleportKind) {
    Self::count_in(&mut self.teleports, id);

    if kind == TeleportKind::Cut {
      Self::count_in(&mut self.cuts, id);
    }
  }

  /// Adds one to `id`'s count in `counts`.
  fn count_in(counts: &mut IdMap<u64>, id: ObjectId) {
    match counts.get_mut(id) {
      Some(count) => *count += 1,
      None => {
        counts.insert(id, 1);
      }
    }
  }

  /// Writes `place` into the record and level of `id`, reindexing only on a level change; `false` when unknown.
  ///
  /// The same place writes nothing, so a creature moved in place every tick leaves the stamp of the records unchanged.
  fn write_place(&mut self, id: ObjectId, place: ObjectPlace) -> bool {
    match self.get_place(id) {
      None => return false,
      Some(standing) if standing.is_same(&place) => return true,
      Some(_) => {}
    }

    let Some(record) = self.records.get_mut(id) else {
      return false;
    };

    record.position = place.position;
    record.direction = place.direction;
    record.game_vertex = place.game_vertex;

    if self.get_level(id) != place.level {
      self.place_on(id, place.level);
    }

    true
  }

  /// Puts `id` on `level`, or on none, updating the level index.
  pub(super) fn place_on(&mut self, id: ObjectId, level: Option<LevelId>) {
    if let Some(previous) = self.levels.remove(id)
      && let Some(objects) = self.on_level.get_mut(&previous)
    {
      objects.remove(&id);

      if objects.is_empty() {
        self.on_level.remove(&previous);
      }
    }

    if let Some(level) = level {
      self.levels.insert(id, level);
      self.on_level.entry(level).or_default().insert(id);
    }
  }
}
