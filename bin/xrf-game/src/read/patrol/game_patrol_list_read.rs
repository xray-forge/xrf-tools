use xrf_game_console::ConsoleAnswer;
use xrf_game_graph::{GameGraph, GamePatrols};
use xrf_game_loop::LoopStepper;
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_math::glam::Vec3;

use crate::read::game_read::GameRead;
use crate::read::patrol::game_patrol_list_report::GamePatrolListReport;
use crate::read::patrol::game_patrol_list_row::GamePatrolListRow;
use crate::state::game_state::GameState;

/// `patrol_list` read: up to `rows` spawn patrols whose first point lies on the actor's level, by the straight distance
/// from the actor to their nearest point, then by name. It walks the patrols once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GamePatrolListRead {
  pub rows: usize,
}

impl GamePatrolListRead {
  /// Default row count.
  pub(crate) const ROWS: usize = 50;

  /// Most rows a read lists.
  pub(crate) const MAX_ROWS: usize = 200;
}

impl GameRead for GamePatrolListRead {
  type Report = GamePatrolListReport;

  fn read(self, stepper: &LoopStepper<GameState>) -> GamePatrolListReport {
    let state: &GameState = stepper.get_state();
    let objects: &ObjectRegistry = &state.world.objects;
    // The patrols and graph the patrol followers walk by, which A-Life shares.
    let patrols: &GamePatrols = &state.static_data.navigation.patrols;
    let graph: &GameGraph = &state.static_data.navigation.graph;
    let player: ObjectId = state.world.player;
    let Some(level) = objects.get_level(player) else {
      return GamePatrolListReport::default();
    };
    let Some(actor): Option<Vec3> = objects.get_records().get(player).map(|record| record.position) else {
      return GamePatrolListReport::default();
    };
    let mut rows: Vec<GamePatrolListRow> = patrols
      .iter()
      .filter(|(_, patrol)| {
        patrol
          .points
          .first()
          .and_then(|point| graph.get_vertex(point.game_vertex))
          .is_some_and(|vertex| vertex.level == level)
      })
      .map(|(name, patrol)| GamePatrolListRow {
        name: String::from(name),
        points: patrol.points.len(),
        distance_m: patrol
          .points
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
