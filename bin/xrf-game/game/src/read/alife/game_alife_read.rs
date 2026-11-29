use xrf_game_alife::AlifeStatus;
use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;
use xrf_game_objects::{IdMap, ObjectGroup, ObjectId, ObjectRecord, ObjectRegistry};
use xrf_math::glam::Vec3;

use crate::read::alife::game_alife_lists::GameAlifeLists;
use crate::read::alife::game_alife_near::GameAlifeNear;
use crate::read::alife::game_alife_near_object::GameAlifeNearObject;
use crate::read::alife::game_alife_near_squad::GameAlifeNearSquad;
use crate::read::alife::game_alife_report::GameAlifeReport;
use crate::read::game_read::GameRead;
use crate::state::game_state::GameState;

/// The A-Life read: where A-Life stands over the game's registry, and, up to `rows` each, the online objects and the
/// squads with members online nearest the player, sorted on the loop's thread by squared distance, ties by id. The
/// console's `alife_status` asks for no rows; the developer layer's A-Life panel for its lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GameAlifeRead {
  pub rows: usize,
}

impl GameAlifeRead {
  /// `alife_status`'s read: where A-Life stands, no lists.
  pub(crate) const STATUS: Self = Self { rows: 0 };

  /// The A-Life panel's read: its lists hold 50 rows each.
  pub(crate) const PANEL: Self = Self { rows: 50 };

  /// The lists as measured from the `player`, none where the registry holds no record of it; for no rows nothing is
  /// weighed, so `alife_status` stays a read in constant time.
  fn find_lists(&self, objects: &ObjectRegistry, player: ObjectId) -> Option<GameAlifeLists> {
    let at: Vec3 = objects.get_records().get(player)?.position;

    if self.rows == 0 {
      return Some(GameAlifeLists::default());
    }

    Some(GameAlifeLists {
      objects: Self::find_objects(objects, player, at, self.rows),
      squads: Self::find_squads(objects, at, self.rows),
    })
  }

  /// The online objects nearest `at` but the `player`, up to `rows`, the nearest first.
  fn find_objects(objects: &ObjectRegistry, player: ObjectId, at: Vec3, rows: usize) -> Vec<GameAlifeNearObject> {
    let records: &IdMap<ObjectRecord> = objects.get_records();
    let weighed: Vec<GameAlifeNear> = objects
      .get_online()
      .iter()
      .filter(|(id, _)| *id != player)
      .filter_map(|(id, _)| {
        records.get(id).map(|record| GameAlifeNear {
          id,
          squared: record.position.distance_squared(at),
        })
      })
      .collect();

    GameAlifeNear::keep_nearest(weighed, rows)
      .into_iter()
      .filter_map(|near| {
        let record: &ObjectRecord = records.get(near.id)?;

        Some(GameAlifeNearObject {
          id: near.id,
          section: record.section.clone(),
          name: record.name.clone(),
          distance: near.squared.sqrt(),
          since: objects.get_online().get(near.id)?.since,
        })
      })
      .collect()
  }

  /// The squads with members online whose nearest online member stands nearest `at`, up to `rows`, the nearest first.
  fn find_squads(objects: &ObjectRegistry, at: Vec3, rows: usize) -> Vec<GameAlifeNearSquad> {
    let records: &IdMap<ObjectRecord> = objects.get_records();
    let weighed: Vec<GameAlifeNear> = objects
      .get_groups()
      .iter()
      .filter_map(|(id, group)| {
        let squared: f32 = group
          .members
          .iter()
          .filter(|member| objects.is_online(**member))
          .filter_map(|member| records.get(*member))
          .map(|record| record.position.distance_squared(at))
          .min_by(f32::total_cmp)?;

        Some(GameAlifeNear { id, squared })
      })
      .collect();

    GameAlifeNear::keep_nearest(weighed, rows)
      .into_iter()
      .filter_map(|near| {
        let group: &ObjectGroup = objects.get_groups().get(near.id)?;

        Some(GameAlifeNearSquad {
          id: near.id,
          name: records.get(near.id)?.name.clone(),
          online: group
            .members
            .iter()
            .filter(|member| objects.is_online(**member))
            .count(),
          members: group.members.len(),
          smart: group
            .smart
            .and_then(|smart| records.get(smart))
            .map(|smart| smart.name.clone()),
          distance: near.squared.sqrt(),
        })
      })
      .collect()
  }
}

impl GameRead for GameAlifeRead {
  type Report = GameAlifeReport;

  fn read(self, stepper: &LoopStepper<GameState>) -> GameAlifeReport {
    let state: &GameState = stepper.get_state();
    let objects: &ObjectRegistry = &state.progress.objects;

    GameAlifeReport {
      status: state.progress.alife.get_status(objects),
      lists: self.find_lists(objects, state.progress.player),
    }
  }

  /// Where A-Life stands, then what its last update did, as `AlifeStatus` says them.
  fn describe(report: GameAlifeReport) -> ConsoleAnswer {
    let status: AlifeStatus = report.status;

    ConsoleAnswer::succeed(
      status
        .describe_state()
        .into_iter()
        .chain(status.describe_update())
        .collect(),
    )
  }
}
