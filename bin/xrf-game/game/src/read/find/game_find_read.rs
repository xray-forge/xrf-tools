use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;
use xrf_game_objects::{IdMap, ObjectId, ObjectRecord, ObjectRegistry};
use xrf_math::glam::Vec3;

use crate::read::alife::game_alife_near::GameAlifeNear;
use crate::read::alife::game_alife_read::GameAlifeRead;
use crate::read::find::game_find_report::GameFindReport;
use crate::read::find::game_find_row::GameFindRow;
use crate::read::game_read::GameRead;
use crate::state::game_state::GameState;

/// The find read: the objects of the registry, on any level, online or not, whose name, section, class name or story id
/// holds `text`, ignoring ASCII case, or whose id it is where it is a number; up to `rows` of them, those on the actor's
/// level nearest the actor first (ties by id), then the rest in id order, with how many more matched. It walks the
/// records once and sorts only the rows it keeps from the actor's level. The console's `find` and the bridge's `find`
/// read ask it; its bounds are the bridge's (`GameReadSubject::check`), which both run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameFindRead {
  pub text: String,
  pub rows: usize,
}

impl GameFindRead {
  /// The rows a find answers unless asked for more or fewer: the panels' count.
  pub(crate) const ROWS: usize = GameAlifeRead::PANEL.rows;

  /// Whether object `id`, `record`, is one `needle` (the text, trimmed) finds: its name, section, class name or story id
  /// holds it, ignoring ASCII case, or it is the object `asked` names by its id.
  fn is_match(id: ObjectId, record: &ObjectRecord, needle: &str, asked: Option<ObjectId>) -> bool {
    asked == Some(id)
      || Self::holds(&record.name, needle)
      || Self::holds(&record.section, needle)
      || Self::holds(record.class.get_class_name(), needle)
      || record
        .story_id
        .is_some_and(|story_id| Self::holds(&story_id.to_string(), needle))
  }

  /// Whether `haystack` holds `needle`, ignoring ASCII case, with nothing allocated: a read walks every record.
  fn holds(haystack: &str, needle: &str) -> bool {
    needle.is_empty()
      || haystack
        .as_bytes()
        .windows(needle.len())
        .any(|window| window.eq_ignore_ascii_case(needle.as_bytes()))
  }

  /// The row of object `id`, `record`, measured from `actor`, where the actor stands, given only for an object on the
  /// actor's level.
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
    let objects: &ObjectRegistry = &state.progress.objects;
    let records: &IdMap<ObjectRecord> = objects.get_records();
    let player: ObjectId = state.progress.player;
    // The level the game plays, as A-Life's switch weighs it: the player's own record may still name the level the
    // spawn stood it on.
    let actor_level: Option<u8> = state.level.graph_level;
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

  /// A row a line, then how many more matched, or that none did.
  fn describe(report: GameFindReport) -> ConsoleAnswer {
    ConsoleAnswer::succeed(report.describe())
  }
}
