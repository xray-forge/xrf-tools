use std::time::{Duration, Instant};

use xrf_game_devtools::{DevtoolsAnswerAge, DevtoolsCreatures, DevtoolsCreaturesPanel, DevtoolsPanel};
use xrf_game_server::GamePanelRead;

use crate::devtools::commands::game_inspect_command::GameInspectCommand;
use crate::devtools::game_creature_list::GameCreatureList;
use crate::devtools::game_panel_context::GamePanelContext;
use crate::devtools::game_panel_request::GamePanelRequest;
use crate::devtools::game_panel_source::GamePanelSource;

/// Game side of a panel listing creatures as `L` reads them, at most four times a second while open, one read in
/// flight.
///
/// A clicked row inspects its creature.
pub(crate) struct GameCreaturesPanel<L: GameCreatureList> {
  view: DevtoolsCreaturesPanel,
  read: GamePanelRead<L::Read>,
}

impl<L: GameCreatureList> Default for GameCreaturesPanel<L> {
  fn default() -> Self {
    Self {
      view: DevtoolsCreaturesPanel::new(L::KIND, L::EMPTY),
      read: GamePanelRead::every(Self::PERIOD),
    }
  }
}

impl<L: GameCreatureList> GameCreaturesPanel<L> {
  /// Minimum gap between reads: four a second.
  const PERIOD: Duration = Duration::from_millis(250);

  pub(crate) fn get_view_mut(&mut self) -> &mut DevtoolsCreaturesPanel {
    &mut self.view
  }
}

impl<L: GameCreatureList> GamePanelSource for GameCreaturesPanel<L> {
  fn lend_view(&mut self) -> &mut dyn DevtoolsPanel {
    self.get_view_mut()
  }

  /// Shows an arrived read with its age and requests the next when due and a game runs.
  fn fill(&mut self, context: &GamePanelContext<'_>) {
    let now: Instant = context.now;
    let creatures: &mut DevtoolsCreatures = self.view.get_creatures_mut();

    if self.read.poll(now)
      && let Some(report) = self.read.get_report()
    {
      creatures.summary = L::describe(report);
      creatures.nearest = L::create_table(report);
    }

    if let Some(game_loop) = context.game_loop {
      self.read.ask_if_due(game_loop, L::READ, now);
    }

    creatures.answer = if self.read.is_lost() {
      DevtoolsAnswerAge::Lost
    } else {
      self
        .read
        .get_age(now)
        .map_or(DevtoolsAnswerAge::Waiting, |age| DevtoolsAnswerAge::Answered { age })
    };
  }

  /// Drops the read in flight.
  fn shut(&mut self) {
    self.read.let_go();
  }

  /// Takes clicked rows as console lines inspecting their creatures.
  fn take_requests(&mut self) -> Vec<GamePanelRequest> {
    let asked: Vec<usize> = self.view.get_creatures_mut().take_asked();

    asked
      .into_iter()
      .filter_map(|row| L::find_creature(self.read.get_report()?, row))
      .filter_map(|id| {
        GameInspectCommand::create_object_line(id)
          .inspect_err(|error| log::error!("A creature row's inspect line is refused: {error}"))
          .ok()
      })
      .map(GamePanelRequest::Console)
      .collect()
  }
}
