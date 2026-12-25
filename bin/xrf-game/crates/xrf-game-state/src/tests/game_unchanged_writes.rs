//! Holds that an idle tick stamps nothing it leaves as it was: with the player standing armed and a stalker standing
//! armed beside it, no order given, every store row whose change tick a step moves and every registry table whose
//! stamp it moves holds a different value after it. A writer rewriting an unchanged value stamps its row or table each
//! tick, so every subscribed model keyed by it is built again and the digest's change ticks move for nothing; the
//! failure names each such write.

use xrf_collections::{BTreeMap, BTreeSet};
use xrf_game_archive::{Archived, DigestWriter, StateHasher, StateKey, StateWriter};
use xrf_game_loop::LoopStepper;
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::fixtures::combat_fixtures::{add_shooter, arm, armed_walking_state};
use crate::fixtures::fixture_states::{STEP, player_id};
use crate::state::digest::game_state_digests::GameStateDigests;
use crate::state::game_state::GameState;

/// Ticks stepped before any is checked: the player lands on the floor, both draw their rifles and the stalker's
/// presentation settles.
const SETTLE_TICKS: u64 = 200;

/// Idle ticks checked after the settling.
const CHECKED_TICKS: u64 = 20;

/// The registry tables a subscribed model may key by, each by its field in the digest with its stamp.
const TABLES: [RegistryTable; 13] = [
  RegistryTable::new("records", |objects| objects.get_records().get_stamp()),
  RegistryTable::new("creatures", |objects| objects.get_creatures().get_stamp()),
  RegistryTable::new("ammo", |objects| objects.get_ammo().get_stamp()),
  RegistryTable::new("items", |objects| objects.get_items().get_stamp()),
  RegistryTable::new("weapons", |objects| objects.get_weapons().get_stamp()),
  RegistryTable::new("boxes", |objects| objects.get_boxes().get_stamp()),
  RegistryTable::new("schedules", |objects| objects.get_schedules().get_stamp()),
  RegistryTable::new("groups", |objects| objects.get_groups().get_stamp()),
  RegistryTable::new("members", |objects| objects.get_members().get_stamp()),
  RegistryTable::new("traders", |objects| objects.get_traders().get_stamp()),
  RegistryTable::new("visuals", |objects| objects.get_visuals().get_stamp()),
  RegistryTable::new("online", |objects| objects.get_online().get_stamp()),
  RegistryTable::new("children", ObjectRegistry::get_children_stamp),
];

/// A registry table by its field under `world.objects` and how to read its stamp.
struct RegistryTable {
  field: &'static str,
  get_stamp: fn(&ObjectRegistry) -> u64,
}

impl RegistryTable {
  const fn new(field: &'static str, get_stamp: fn(&ObjectRegistry) -> u64) -> Self {
    Self { field, get_stamp }
  }
}

/// A store row by the path of its store in the world (`stores.weapons.holders`) and its object's raw id.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct RowKey {
  store: String,
  id: u64,
}

/// A store row as one walk found it: its change tick and the digest of its value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct RowSeen {
  changed_tick: u64,
  value: u64,
}

/// What the state looked like after one step: every store row, and each registry table's stamp with the digest of its
/// rows.
struct Snapshot {
  rows: BTreeMap<RowKey, RowSeen>,
  tables: Vec<TableSeen>,
}

/// One registry table as a snapshot found it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TableSeen {
  stamp: u64,
  value: Option<u64>,
}

impl Snapshot {
  fn of(state: &GameState) -> Self {
    let mut walk: RowWalk = RowWalk::default();
    let fields: GameStateDigests = GameStateDigests::of(0, state);

    state.world.write(&mut walk);

    Self {
      rows: walk.rows,
      tables: TABLES
        .iter()
        .map(|table| TableSeen {
          stamp: (table.get_stamp)(&state.world.objects),
          value: fields.fields.get_hash(&format!("world.objects.{}", table.field)),
        })
        .collect(),
    }
  }

  /// Lists what moved from `before` to `self` with no value changed: each store row whose change tick moved over an
  /// equal value, and each table whose stamp moved over equal rows.
  fn list_unchanged_writes(&self, before: &Self) -> Vec<String> {
    let mut writes: Vec<String> = self
      .rows
      .iter()
      .filter_map(|(key, now)| {
        let was: &RowSeen = before.rows.get(key)?;

        (was.changed_tick != now.changed_tick && was.value == now.value).then(|| {
          format!(
            "world.{} row {}",
            key.store,
            ObjectId::of_raw(key.id).map_or_else(|| key.id.to_string(), |id| id.to_string())
          )
        })
      })
      .collect();

    writes.extend(
      TABLES
        .iter()
        .zip(before.tables.iter().zip(&self.tables))
        .filter(|(_, (was, now))| was.stamp != now.stamp && was.value == now.value)
        .map(|(table, _)| format!("world.objects.{} table", table.field)),
    );

    writes
  }
}

/// One level of the walk down to the value written next.
#[derive(Clone, Copy, Debug)]
enum WalkLevel {
  /// A struct's field, empty until the struct names its first.
  Field(&'static str),
  /// The items of a list, set or map, or a variant's payload.
  Nested,
}

/// Which part of a store row a walk is in: a struct whose first field is `id`, then `changed_tick`, then `value`, as
/// `xrf-game-world`'s rows write themselves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RowPart {
  Id,
  ChangedTick,
  Value,
}

/// A store row being written.
#[derive(Debug)]
struct OpenRow {
  /// The level of the row's struct.
  level: usize,
  part: RowPart,
  id: u64,
  changed_tick: u64,
  value: StateHasher,
}

/// A writing of the world that keeps every store row by its store's path and id, each with its change tick and the
/// digest of its value, the digest's own writing, so a stamped row whose value did not change is found by comparing
/// two walks.
#[derive(Debug, Default)]
struct RowWalk {
  levels: Vec<WalkLevel>,
  row: Option<OpenRow>,
  rows: BTreeMap<RowKey, RowSeen>,
}

impl RowWalk {
  /// Writes one value as `write` writes it into the open row's value, the row's id or change tick taken by `read`; a
  /// value written where a row's id or tick should be shows the struct is no row.
  fn feed(&mut self, write: impl Fn(&mut DigestWriter<'_>), read: Option<u64>) {
    let Some(row) = &mut self.row else {
      return;
    };

    match (row.part, read) {
      (RowPart::Value, _) => write(&mut DigestWriter::new(&mut row.value)),
      (RowPart::Id, Some(value)) => row.id = value,
      (RowPart::ChangedTick, Some(value)) => row.changed_tick = value,
      _ => self.row = None,
    }
  }

  /// Returns whether a row's value is being written, below the level of its struct.
  fn is_in_value(&self) -> bool {
    self.row.as_ref().is_some_and(|row| row.part == RowPart::Value)
  }

  /// Closes the row whose struct ends at `level`, keeping it by its store's path.
  fn close(&mut self, level: usize) {
    let Some(row) = self.row.take_if(|row| row.level == level) else {
      return;
    };

    if row.part != RowPart::Value {
      return;
    }

    let store: String = self.levels[..level]
      .iter()
      .filter_map(|level| match level {
        WalkLevel::Field(name) if !name.is_empty() => Some(*name),
        _ => None,
      })
      .collect::<Vec<&str>>()
      .join(".");

    self.rows.insert(
      RowKey { store, id: row.id },
      RowSeen {
        changed_tick: row.changed_tick,
        value: row.value.get_hash(),
      },
    );
  }
}

impl StateWriter for RowWalk {
  fn is_digest(&self) -> bool {
    true
  }

  fn write_u8(&mut self, value: u8) {
    self.feed(|writer| writer.write_u8(value), None);
  }

  fn write_u16(&mut self, value: u16) {
    self.feed(|writer| writer.write_u16(value), None);
  }

  fn write_u32(&mut self, value: u32) {
    self.feed(|writer| writer.write_u32(value), None);
  }

  fn write_u64(&mut self, value: u64) {
    self.feed(|writer| writer.write_u64(value), Some(value));
  }

  fn write_i8(&mut self, value: i8) {
    self.feed(|writer| writer.write_i8(value), None);
  }

  fn write_i16(&mut self, value: i16) {
    self.feed(|writer| writer.write_i16(value), None);
  }

  fn write_i32(&mut self, value: i32) {
    self.feed(|writer| writer.write_i32(value), None);
  }

  fn write_i64(&mut self, value: i64) {
    self.feed(|writer| writer.write_i64(value), None);
  }

  fn write_length(&mut self, value: usize) {
    self.feed(|writer| writer.write_length(value), None);
  }

  fn write_bool(&mut self, value: bool) {
    self.feed(|writer| writer.write_bool(value), None);
  }

  fn write_f32(&mut self, value: f32) {
    self.feed(|writer| writer.write_f32(value), None);
  }

  fn write_f64(&mut self, value: f64) {
    self.feed(|writer| writer.write_f64(value), None);
  }

  fn write_str(&mut self, value: &str) {
    self.feed(|writer| writer.write_str(value), None);
  }

  fn write_bytes(&mut self, value: &[u8]) {
    self.feed(|writer| writer.write_bytes(value), None);
  }

  fn write_key(&mut self, space: &'static str, key: StateKey) {
    self.feed(|writer| writer.write_key(space, key), None);
  }

  fn begin_struct(&mut self) {
    self.levels.push(WalkLevel::Field(""));
  }

  fn write_field(&mut self, name: &'static str) {
    let Some(level) = self.levels.len().checked_sub(1) else {
      return;
    };

    self.levels[level] = WalkLevel::Field(name);

    match &mut self.row {
      Some(row) if row.level == level => match (row.part, name) {
        (RowPart::Id, "changed_tick") => row.part = RowPart::ChangedTick,
        (RowPart::ChangedTick, "value") => row.part = RowPart::Value,
        _ => self.row = None,
      },
      Some(_) => {}
      None if name == "id" => {
        self.row = Some(OpenRow {
          level,
          part: RowPart::Id,
          id: 0,
          changed_tick: 0,
          value: StateHasher::default(),
        });
      }
      None => {}
    }
  }

  fn end_struct(&mut self) {
    self.levels.pop();
    self.close(self.levels.len());
  }

  fn begin_sequence(&mut self, length: usize) {
    if self.is_in_value() {
      self.feed(|writer| writer.begin_sequence(length), None);
    }

    self.levels.push(WalkLevel::Nested);
  }

  fn end_sequence(&mut self) {
    self.levels.pop();
  }

  fn begin_array(&mut self, _length: usize) {}

  fn end_array(&mut self) {}

  fn begin_variant(&mut self, name: &'static str, tag: u8) {
    if self.is_in_value() {
      self.feed(|writer| writer.begin_variant(name, tag), None);
    }

    self.levels.push(WalkLevel::Nested);
  }

  fn end_variant(&mut self) {
    self.levels.pop();
  }
}

#[test]
fn an_idle_tick_stamps_no_row_or_table_it_leaves_unchanged() {
  let mut game: GameState = armed_walking_state();
  let stalker: ObjectId = add_shooter(&mut game);

  arm(&mut game, (player_id(), 30));
  arm(&mut game, (stalker, 30));

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, game);

  for _ in 0..SETTLE_TICKS {
    stepper.step([]).expect("a step");
  }

  let mut before: Snapshot = Snapshot::of(stepper.get_state());
  let mut writes: BTreeMap<String, BTreeSet<u64>> = BTreeMap::new();

  for _ in 0..CHECKED_TICKS {
    stepper.step([]).expect("a step");

    let now: Snapshot = Snapshot::of(stepper.get_state());

    for write in now.list_unchanged_writes(&before) {
      writes.entry(write).or_default().insert(stepper.get_time().tick);
    }

    before = now;
  }

  assert!(
    stepper.get_state().world.objects.is_online(stalker),
    "the stalker stands online"
  );
  assert!(
    writes.is_empty(),
    "idle ticks stamped rows and tables with no value changed:\n{}",
    writes
      .iter()
      .map(|(write, ticks)| format!("  {write} on {} of {CHECKED_TICKS} ticks", ticks.len()))
      .collect::<Vec<String>>()
      .join("\n")
  );
}
