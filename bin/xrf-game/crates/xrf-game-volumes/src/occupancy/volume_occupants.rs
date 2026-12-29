use xrf_game_objects::ObjectId;
use xrf_game_serialization::StateSerialize;

use crate::occupancy::volume_event::VolumeEvent;
use crate::occupancy::volume_event_kind::VolumeEventKind;
use crate::occupancy::volume_occupant::VolumeOccupant;

/// Online creatures inside each volume of the played level, dead ones too, as of the last tick. Saved, so a load tells
/// of nobody entering where they already stood.
#[derive(Clone, Debug, Default, Eq, PartialEq, StateSerialize)]
pub struct VolumeOccupants {
  /// Sorted by creature, then volume.
  rows: Vec<VolumeOccupant>,
}

impl VolumeOccupants {
  /// Returns every creature inside a volume, sorted by creature and then volume.
  pub fn get_rows(&self) -> &[VolumeOccupant] {
    &self.rows
  }

  /// Returns the volumes that `creature` is inside of, in id order.
  pub fn list_volumes(&self, creature: ObjectId) -> impl Iterator<Item = ObjectId> {
    self.list_rows(creature).map(|row| row.volume)
  }

  /// Returns whether `creature` is inside a volume whose object has the `name`, in any case.
  pub fn is_inside(&self, creature: ObjectId, name: &str) -> bool {
    self
      .list_rows(creature)
      .any(|row| row.placement.get_name().eq_ignore_ascii_case(name))
  }

  /// Returns the creatures inside `volume`, in id order.
  pub fn list_occupants(&self, volume: ObjectId) -> impl Iterator<Item = ObjectId> {
    self
      .rows
      .iter()
      .filter(move |row| row.volume == volume)
      .map(|row| row.creature)
  }

  /// Replaces the rows with `rows` of any order, and adds to `events` what that changes: every exit, then every
  /// entrance.
  pub fn replace(&mut self, mut rows: Vec<VolumeOccupant>, events: &mut Vec<VolumeEvent>) {
    rows.sort_unstable();

    if rows == self.rows {
      return;
    }

    let previous: Vec<VolumeOccupant> = std::mem::replace(&mut self.rows, rows);

    events.extend(Self::list_missing(&previous, &self.rows, VolumeEventKind::Exited));
    events.extend(Self::list_missing(&self.rows, &previous, VolumeEventKind::Entered));
  }

  /// Returns the rows of `creature`.
  fn list_rows(&self, creature: ObjectId) -> impl Iterator<Item = &VolumeOccupant> {
    let start: usize = self.rows.partition_point(|row| row.creature < creature);

    self.rows[start..]
      .iter()
      .take_while(move |row| row.creature == creature)
  }

  /// Returns an event of `kind` for each of `rows` that is not among the sorted `others`.
  fn list_missing(
    rows: &[VolumeOccupant],
    others: &[VolumeOccupant],
    kind: VolumeEventKind,
  ) -> impl Iterator<Item = VolumeEvent> {
    rows
      .iter()
      .filter(|row| others.binary_search(row).is_err())
      .map(move |row| VolumeEvent {
        creature: row.creature,
        volume: row.volume,
        placement: row.placement.clone(),
        kind,
      })
  }
}
