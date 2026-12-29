use xrf_game_console::ConsoleAnswer;
use xrf_game_graph::GamePatrols;
use xrf_game_loop::LoopStepper;
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_state::GameState;
use xrf_math::glam::Vec3;

use crate::read::game_read::GameRead;
use crate::read::patrol::game_patrol_list_report::GamePatrolListReport;
use crate::read::patrol::game_patrol_list_row::GamePatrolListRow;

/// Read of `patrol list`: up to `rows` patrols of the actor's level, ordered by the straight
/// distance to their nearest point, then by name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GamePatrolListRead {
  pub(crate) rows: usize,
}

impl GamePatrolListRead {
  /// Default number of rows.
  pub(crate) const ROWS: usize = 50;

  /// Maximum number of rows.
  pub(crate) const MAX_ROWS: usize = 200;
}

impl GameRead for GamePatrolListRead {
  type Report = GamePatrolListReport;

  fn read(self, stepper: &LoopStepper<GameState>) -> GamePatrolListReport {
    let state: &GameState = stepper.get_state();
    let objects: &ObjectRegistry = &state.world.objects;
    let patrols: &GamePatrols = &state.static_data.patrols;
    let player: ObjectId = state.world.player;
    let Some(level) = objects.get_level(player) else {
      return GamePatrolListReport::default();
    };
    let Some(actor): Option<Vec3> = objects.get_records().get(player).map(|record| record.position) else {
      return GamePatrolListReport::default();
    };
    let mut rows: Vec<GamePatrolListRow> = patrols
      .iter()
      .filter(|(_, patrol)| patrol.get_level() == level && !patrol.get_points().is_empty())
      .map(|(name, patrol)| GamePatrolListRow {
        name: String::from(name),
        points: patrol.get_points().len(),
        distance_m: patrol
          .get_points()
          .iter()
          .map(|point| point.position.distance(actor))
          .fold(f32::INFINITY, f32::min),
      })
      .collect();

    rows.sort_by(|first, second| {
      first
        .distance_m
        .total_cmp(&second.distance_m)
        .then_with(|| first.name.cmp(&second.name))
    });

    let more: usize = rows.len().saturating_sub(self.rows);

    rows.truncate(self.rows);

    GamePatrolListReport { rows, more }
  }

  fn describe(report: GamePatrolListReport) -> ConsoleAnswer {
    ConsoleAnswer::succeed(report.describe())
  }
}
