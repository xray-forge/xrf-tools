use std::time::{Duration, Instant};

use xrf_game_devtools::{
  DevtoolsAnswerAge, DevtoolsPanel, DevtoolsPaths, DevtoolsPathsPanel, DevtoolsTable, DevtoolsTableColumn,
};
use xrf_game_loop::LoopClock;
use xrf_game_server::{GameCreaturePath, GameCreaturePathsRead, GameCreaturePathsReport, GamePanelRead};

use crate::devtools::commands::game_inspect_command::GameInspectCommand;
use crate::devtools::game_panel_ask::GamePanelAsk;
use crate::devtools::game_panel_context::GamePanelContext;
use crate::devtools::game_panel_source::GamePanelSource;

/// Game side of the creature paths panel: a loop read at most four times a second while open, one in flight, turned
/// into lines and a table whose clicked row inspects its creature.
pub(crate) struct GamePathsPanel {
  view: DevtoolsPathsPanel,
  read: GamePanelRead<GameCreaturePathsRead>,
}

impl Default for GamePathsPanel {
  fn default() -> Self {
    Self {
      view: DevtoolsPathsPanel::default(),
      read: GamePanelRead::every(Self::PERIOD),
    }
  }
}

impl GamePathsPanel {
  /// Minimum gap between reads: four a second.
  const PERIOD: Duration = Duration::from_millis(250);

  pub(crate) fn get_view_mut(&mut self) -> &mut DevtoolsPathsPanel {
    &mut self.view
  }

  /// Shows `report` in `paths`.
  fn show_report(paths: &mut DevtoolsPaths, report: &GameCreaturePathsReport) {
    paths.summary = report.describe();
    paths.creatures = Self::create_creatures(&report.nearest);
  }

  /// Creates one row per creature, nearest first.
  fn create_creatures(creatures: &[GameCreaturePath]) -> DevtoolsTable {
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
    let show = |value: Option<String>| value.unwrap_or_else(|| String::from("-"));

    for creature in creatures {
      table.push(vec![
        creature.id.to_string(),
        creature.name.clone(),
        show(creature.source.map(String::from)),
        String::from(creature.state.get_name()),
        format!("{:.1}", creature.speed_m_per_s),
        format!("{:.1}", creature.asked_speed_m_per_s),
        show(creature.left_m.map(|left| format!("{left:.1}"))),
        show(
          creature
            .blocked_ticks
            .map(|ticks| format!("{:.1}", ticks as f64 / f64::from(LoopClock::DEFAULT_TICK_RATE))),
        ),
        show(creature.gives_way_to.map(|id| id.to_string())),
        show(creature.beside.map(|id| id.to_string())),
        format!("{:.1}", creature.distance_m),
      ]);
    }

    table
  }
}

impl GamePanelSource for GamePathsPanel {
  fn lend_view(&mut self) -> &mut dyn DevtoolsPanel {
    self.get_view_mut()
  }

  /// Fills the panel: shows an arrived read, asks the next when due (not without a game), and shows the data's age.
  fn fill(&mut self, context: &GamePanelContext<'_>) {
    let now: Instant = context.now;
    let paths: &mut DevtoolsPaths = self.view.get_paths_mut();

    if self.read.poll(now)
      && let Some(report) = self.read.get_report()
    {
      Self::show_report(paths, report);
    }

    if let Some(game_loop) = context.game_loop {
      self.read.ask_if_due(game_loop, GameCreaturePathsRead::PANEL, now);
    }

    paths.answer = if self.read.is_lost() {
      DevtoolsAnswerAge::Lost
    } else {
      self
        .read
        .get_age(now)
        .map_or(DevtoolsAnswerAge::Waiting, |age| DevtoolsAnswerAge::Answered { age })
    };
  }

  /// Drops the read in flight while shut.
  fn shut(&mut self) {
    self.read.let_go();
  }

  /// Takes clicked rows as console lines inspecting their creatures.
  fn take_asks(&mut self) -> Vec<GamePanelAsk> {
    let asked: Vec<usize> = self.view.get_paths_mut().take_asked();

    asked
      .into_iter()
      .filter_map(|row| self.read.get_report()?.nearest.get(row).map(|creature| creature.id))
      .filter_map(|id| {
        GameInspectCommand::create_object_line(id)
          .inspect_err(|refusal| log::error!("A creature path row's inspect line is refused: {refusal}"))
          .ok()
      })
      .map(GamePanelAsk::Console)
      .collect()
  }
}
