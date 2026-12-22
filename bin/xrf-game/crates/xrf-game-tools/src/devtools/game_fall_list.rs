use xrf_game_devtools::{DevtoolsPanelKind, DevtoolsTable, DevtoolsTableColumn};
use xrf_game_objects::ObjectId;
use xrf_game_server::{GameCreatureFallsRead, GameCreatureFallsReport};

use crate::devtools::game_creature_list::GameCreatureList;

/// The creatures off their feet or worn down by hits, as the creature falls panel lists them.
pub(crate) struct GameFallList;

impl GameCreatureList for GameFallList {
  type Read = GameCreatureFallsRead;

  const KIND: DevtoolsPanelKind = DevtoolsPanelKind::Falls;

  const READ: GameCreatureFallsRead = GameCreatureFallsRead::PANEL;

  const EMPTY: &'static str = "No creature is down or worn";

  fn describe(report: &GameCreatureFallsReport) -> Vec<String> {
    report.describe()
  }

  fn create_table(report: &GameCreatureFallsReport) -> DevtoolsTable {
    let mut table: DevtoolsTable = DevtoolsTable::new(vec![
      DevtoolsTableColumn::number("id"),
      DevtoolsTableColumn::text("name"),
      DevtoolsTableColumn::text("state"),
      DevtoolsTableColumn::number("for s"),
      DevtoolsTableColumn::number("m/s"),
      DevtoolsTableColumn::number("calm s"),
      DevtoolsTableColumn::text("motion"),
      DevtoolsTableColumn::number("worn"),
      DevtoolsTableColumn::number("staggers at"),
      DevtoolsTableColumn::number("falls at m/s"),
      DevtoolsTableColumn::number("m"),
    ]);
    let round = |value: Option<f32>| Self::show(value.map(|value| format!("{value:.1}")));
    let precise = |value: Option<f32>| Self::show(value.map(|value| format!("{value:.2}")));

    for creature in &report.nearest {
      table.push(vec![
        creature.id.to_string(),
        creature.name.clone(),
        String::from(creature.state.get_name()),
        round(creature.since_s),
        format!("{:.1}", creature.speed_m_per_s),
        round(creature.calm_s),
        Self::show(creature.motion.clone()),
        precise(creature.worn),
        precise(creature.stagger_threshold),
        round(creature.knockdown_speed_m_per_s),
        format!("{:.1}", creature.distance_m),
      ]);
    }

    table
  }

  fn find_creature(report: &GameCreatureFallsReport, row: usize) -> Option<ObjectId> {
    report.nearest.get(row).map(|creature| creature.id)
  }
}
