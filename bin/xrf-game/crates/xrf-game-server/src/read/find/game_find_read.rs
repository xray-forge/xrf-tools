use xrf_game_console::ConsoleAnswer;
use xrf_game_graph::LevelId;
use xrf_game_loop::LoopStepper;
use xrf_game_objects::{EntityName, IdMap, ObjectId, ObjectRecord, ObjectRegistry};
use xrf_game_state::GameState;
use xrf_math::glam::Vec3;

use crate::read::alife::game_alife_near::GameAlifeNear;
use crate::read::alife::game_alife_read::GameAlifeRead;
use crate::read::find::game_find_report::GameFindReport;
use crate::read::find::game_find_row::GameFindRow;
use crate::read::game_read::GameRead;

/// Read of objects on any level whose name, entity, placement key or story id contains `text`, ignoring ASCII
/// case, or whose id it is. Lists up to `rows`: those on the actor's level first, nearest first, then the rest by id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameFindRead {
  pub text: String,
  pub rows: usize,
}

impl GameFindRead {
  /// Default number of rows.
  pub const ROWS: usize = GameAlifeRead::PANEL.rows;

  /// Maximum number of rows, also of the bridge `find` read.
  pub const MOST_ROWS: u64 = GameAlifeRead::MOST_ROWS;

  /// Maximum length of the text, in characters.
  pub const MOST_TEXT_CHARS: usize = 200;

  /// Returns whether object `id` matches `needle` by name, entity, placement key or story id, ignoring ASCII case, or
  /// is the object `asked`. `section` is the entity that a config section spelled as `needle` became.
  pub(crate) fn is_match(
    id: ObjectId,
    record: &ObjectRecord,
    needle: &str,
    section: &EntityName,
    asked: Option<ObjectId>,
  ) -> bool {
    asked == Some(id)
      || Self::holds(&record.name, needle)
      || Self::holds(record.entity.as_str(), needle)
      || Self::holds(record.entity.as_str(), section.as_str())
      || record
        .placement
        .as_ref()
        .is_some_and(|key| Self::holds(key.as_str(), needle))
      || record
        .story_id
        .as_ref()
        .is_some_and(|story_id| Self::holds(story_id.as_str(), needle))
  }

  /// Returns whether `haystack` contains `needle`, ignoring ASCII case. Allocates nothing, as it runs for every record.
  fn holds(haystack: &str, needle: &str) -> bool {
    needle.is_empty()
      || haystack
        .as_bytes()
        .windows(needle.len())
        .any(|window| window.eq_ignore_ascii_case(needle.as_bytes()))
  }

  /// Copies the row of object `id`, with its distance from `actor` when both are on one level.
  fn copy(state: &GameState, id: ObjectId, actor: Option<Vec3>) -> Option<GameFindRow> {
    let objects: &ObjectRegistry = &state.world.objects;
    let record: &ObjectRecord = objects.get_records().get(id)?;

    Some(GameFindRow {
      id,
      name: record.name.clone(),
      entity: record.entity.clone(),
      placement: record.placement.as_ref().map(ToString::to_string),
      story_id: record.story_id.as_ref().map(ToString::to_string),
      level: state
        .static_data
        .graph
        .get_level_name(objects.get_level(id))
        .map(String::from),
      is_on_actor_level: actor.is_some(),
      is_online: objects.is_online(id),
      position_m: record.position.to_array(),
      distance_m: actor.map(|actor| record.position.distance(actor)),
    })
  }
}

impl GameRead for GameFindRead {
  type Report = GameFindReport;

  fn read(self, stepper: &LoopStepper<GameState>) -> GameFindReport {
    let state: &GameState = stepper.get_state();
    let objects: &ObjectRegistry = &state.world.objects;
    let records: &IdMap<ObjectRecord> = objects.get_records();
    let player: ObjectId = state.world.player;
    // Read from the table that holds every row's level.
    let actor_level: Option<LevelId> = objects.get_level(player);
    // `None` when the actor is on no level, as no object then shares its level.
    let actor: Option<Vec3> = records
      .get(player)
      .filter(|_| actor_level.is_some())
      .map(|record| record.position);
    let needle: &str = self.text.trim();
    let section: EntityName = EntityName::of_section(needle);
    let asked: Option<ObjectId> = needle.parse::<u64>().ok().and_then(ObjectId::of_raw);
    let mut near: Vec<GameAlifeNear> = Vec::new();
    let mut elsewhere: Vec<ObjectId> = Vec::new();

    for (id, record) in records.iter() {
      if !Self::is_match(id, record, needle, &section, asked) {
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
      .filter_map(|near| Self::copy(state, near.id, actor))
      .collect();
    let room: usize = self.rows - rows.len();

    rows.extend(
      elsewhere
        .into_iter()
        .take(room)
        .filter_map(|id| Self::copy(state, id, None)),
    );

    GameFindReport {
      text: self.text,
      actor_level: state.static_data.graph.get_level_name(actor_level).map(String::from),
      more_matched: matched - rows.len(),
      rows,
    }
  }

  /// Describes one row per line, then the number of further matches.
  fn describe(report: GameFindReport) -> ConsoleAnswer {
    ConsoleAnswer::succeed(report.describe())
  }
}
