use xrf_game_devtools::{DevtoolsPanelKind, DevtoolsTable, DevtoolsTableColumn};
use xrf_game_loop::LoopClock;
use xrf_game_objects::ObjectId;
use xrf_game_server::{GameCreaturePathsRead, GameCreaturePathsReport};

use crate::devtools::game_creature_list::GameCreatureList;

/// The creatures sent somewhere, as the creature paths panel lists them.
pub(crate) struct GamePathList;

impl GameCreatureList for GamePathList {
  type Read = GameCreaturePathsRead;

  const KIND: DevtoolsPanelKind = DevtoolsPanelKind::Paths;

  const READ: GameCreaturePathsRead = GameCreaturePathsRead::PANEL;

  const EMPTY: &'static str = "No creature is sent anywhere";

  fn describe(report: &GameCreaturePathsReport) -> Vec<String> {
    report.describe()
  }

  fn create_table(report: &GameCreaturePathsReport) -> DevtoolsTable {
    let mut table: DevtoolsTable = DevtoolsTable::new(vec![
      DevtoolsTableColumn::number("id"),
      DevtoolsTableColumn::text("name"),
      DevtoolsTableColumn::text("sent by"),
      DevtoolsTableColumn::text("state"),
      DevtoolsTableColumn::number("m/s"),
      DevtoolsTableColumn::number("asked"),
      DevtoolsTableColumn::number("left m"),
      DevtoolsTableColumn::number("stuck s"),
      DevtoolsTableColumn::number("way for"),
      DevtoolsTableColumn::number("beside"),
      DevtoolsTableColumn::number("m"),
    ]);

    for creature in &report.nearest {
      table.push(vec![
        creature.id.to_string(),
        creature.name.clone(),
        Self::show(creature.source.map(String::from)),
        String::from(creature.state.get_name()),
        format!("{:.1}", creature.speed_m_per_s),
        format!("{:.1}", creature.asked_speed_m_per_s),
        Self::show(creature.left_m.map(|left| format!("{left:.1}"))),
        Self::show(
          creature
            .blocked_ticks
            .map(|ticks| format!("{:.1}", ticks as f64 / f64::from(LoopClock::DEFAULT_TICK_RATE))),
        ),
        Self::show(creature.gives_way_to.map(|id| id.to_string())),
        Self::show(creature.beside.map(|id| id.to_string())),
        format!("{:.1}", creature.distance_m),
      ]);
    }

    table
  }

  fn find_creature(report: &GameCreaturePathsReport, row: usize) -> Option<ObjectId> {
    report.nearest.get(row).map(|creature| creature.id)
  }
}
