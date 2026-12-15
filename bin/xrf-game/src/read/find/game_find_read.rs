use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;
use xrf_game_objects::{IdMap, ObjectId, ObjectRecord, ObjectRegistry};
use xrf_game_state::GameState;
use xrf_math::glam::Vec3;

use crate::read::alife::game_alife_near::GameAlifeNear;
use crate::read::alife::game_alife_read::GameAlifeRead;
use crate::read::find::game_find_report::GameFindReport;
use crate::read::find::game_find_row::GameFindRow;
use crate::read::game_read::GameRead;

/// Find read: registry objects on any level whose name, section, class name or story id contains `text` (ASCII
/// case-insensitive) or whose id it is, up to `rows`. Actor-level matches come first by distance (ties by id), then the
/// rest by id, with a count of further matches; it walks records once and sorts only kept actor-level rows. Its bounds
/// are the bridge `find` read's too.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameFindRead {
  pub text: String,
  pub rows: usize,
}

impl GameFindRead {
  /// Default row count, the panels'.
  pub(crate) const ROWS: usize = GameAlifeRead::PANEL.rows;

  /// Most objects a read lists.
  pub(crate) const MOST_ROWS: u64 = 200;

  /// Longest text looked for, in characters.
  pub(crate) const MOST_TEXT_CHARS: usize = 200;

  /// Returns whether object `id` with `record` matches trimmed `needle` by name, section, class name or story id,
  /// ignoring ASCII case, or is the object `asked` names by id.
  fn is_match(id: ObjectId, record: &ObjectRecord, needle: &str, asked: Option<ObjectId>) -> bool {
    asked == Some(id)
      || Self::holds(&record.name, needle)
      || Self::holds(&record.section, needle)
      || Self::holds(record.class.get_class_name(), needle)
      || record
        .story_id
        .is_some_and(|story_id| Self::holds(&story_id.to_string(), needle))
  }

  /// Returns whether `haystack` contains `needle`, ignoring ASCII case, without allocating, since a read walks every
  /// record.
  fn holds(haystack: &str, needle: &str) -> bool {
    needle.is_empty()
      || haystack
        .as_bytes()
        .windows(needle.len())
        .any(|window| window.eq_ignore_ascii_case(needle.as_bytes()))
  }

  /// Copies the row of object `id` with `record`, measuring from `actor` when on the actor's level.
  fn copy(objects: &ObjectRegistry, id: ObjectId, record: &ObjectRecord, actor: Option<Vec3>) -> GameFindRow {
    GameFindRow {
      id,
      name: record.name.clone(),
      section: record.section.clone(),
      class: record.class.get_class_name(),
      story_id: record.story_id,
      level: objects.get_level(id),
      is_on_actor_level: actor.is_some(),
      is_online: objects.is_online(id),
      position_m: record.position.to_array(),
      distance_m: actor.map(|actor| record.position.distance(actor)),
    }
  }
}

impl GameRead for GameFindRead {
  type Report = GameFindReport;

  fn read(self, stepper: &LoopStepper<GameState>) -> GameFindReport {
    let state: &GameState = stepper.get_state();
    let objects: &ObjectRegistry = &state.world.objects;
    let records: &IdMap<ObjectRecord> = objects.get_records();
    let player: ObjectId = state.world.player;
    // The actor's level and place both come from its record, out of the table every row's level is read from.
    let actor_level: Option<u8> = objects.get_level(player);
    // Measured from only where the actor stands on a level: an object on none is on no level the actor shares.
    let actor: Option<Vec3> = records
      .get(player)
      .filter(|_| actor_level.is_some())
      .map(|record| record.position);
    let needle: &str = self.text.trim();
    let asked: Option<ObjectId> = needle.parse::<u64>().ok().and_then(ObjectId::of_raw);
    let mut near: Vec<GameAlifeNear> = Vec::new();
    let mut elsewhere: Vec<ObjectId> = Vec::new();

    for (id, record) in records.iter() {
      if !Self::is_match(id, record, needle, asked) {
        continue;
      }

      match actor.filter(|_| objects.get_level(id) == actor_level) {
        Some(at) => near.push(GameAlifeNear {
          id,
          squared: record.position.distance_squared(at),
        }),
        None => elsewhere.push(id),
      }
    }

    let matched: usize = near.len() + elsewhere.len();
    let mut rows: Vec<GameFindRow> = GameAlifeNear::keep_nearest(near, self.rows)
      .into_iter()
      .filter_map(|near| Some(Self::copy(objects, near.id, records.get(near.id)?, actor)))
      .collect();
    let room: usize = self.rows - rows.len();

    rows.extend(
      elsewhere
        .into_iter()
        .take(room)
        .filter_map(|id| Some(Self::copy(objects, id, records.get(id)?, None))),
    );

    GameFindReport {
      text: self.text,
      actor_level,
      more_matched: matched - rows.len(),
      rows,
    }
  }

  /// Describes one row per line, then further matches, or that none matched.
  fn describe(report: GameFindReport) -> ConsoleAnswer {
    ConsoleAnswer::succeed(report.describe())
  }
}
