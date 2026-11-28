use std::time::{Duration, Instant};

use xrf_game_alife::AlifeStatus;
use xrf_game_developer::{DeveloperAlife, DeveloperAnswerAge, DeveloperTable, DeveloperTableColumn};
use xrf_game_loop::GameLoop;

use crate::read::game_alife_lists::GameAlifeLists;
use crate::read::game_alife_near_object::GameAlifeNearObject;
use crate::read::game_alife_near_squad::GameAlifeNearSquad;
use crate::read::game_alife_read::GameAlifeRead;
use crate::read::game_alife_report::GameAlifeReport;
use crate::read::game_panel_read::GamePanelRead;
use crate::state::game_state::GameState;

/// The game's side of the A-Life panel: its read of the running game, asked four times a second at most and only
/// while the panel is open, one in flight, and the panel's lines and tables made from each answer as it comes.
pub(crate) struct GameAlifePanel {
  read: GamePanelRead<GameAlifeRead>,
}

impl Default for GameAlifePanel {
  fn default() -> Self {
    Self {
      read: GamePanelRead::every(Self::PERIOD),
    }
  }
}

impl GameAlifePanel {
  /// How long after one read the next may be asked: four times a second.
  const PERIOD: Duration = Duration::from_millis(250);

  /// Why the lists are empty where the registry holds no record of the player.
  const NO_PLAYER: &'static str = "No list: the registry holds no record of the player to measure from";

  /// Fills `alife` at `now`: takes the answer of the read in flight where it came and shows it, asks `game_loop` the
  /// next read once due, none while no game runs, and tells how fresh what it shows is.
  pub(crate) fn fill(&mut self, alife: &mut DeveloperAlife, game_loop: Option<&GameLoop<GameState>>, now: Instant) {
    if self.read.poll(now)
      && let Some(report) = self.read.get_report()
    {
      Self::show_report(alife, report);
    }

    if let Some(game_loop) = game_loop {
      self.read.ask_if_due(game_loop, GameAlifeRead::PANEL, now);
    }

    alife.answer = if self.read.is_lost() {
      DeveloperAnswerAge::Lost
    } else {
      self
        .read
        .get_age(now)
        .map_or(DeveloperAnswerAge::Waiting, |age| DeveloperAnswerAge::Answered { age })
    };
  }

  /// Lets go of the read in flight while the panel is shut, so nothing is asked or taken until it opens again.
  pub(crate) fn shut(&mut self) {
    self.read.let_go();
  }

  /// Shows `report` in `alife`: the status and the last update as `AlifeStatus` says them, the console's own lines, and
  /// the objects and squads as tables, or why there are none where nothing could be measured from the player.
  fn show_report(alife: &mut DeveloperAlife, report: &GameAlifeReport) {
    let status: &AlifeStatus = &report.status;
    let lists: GameAlifeLists = report.lists.clone().unwrap_or_default();

    alife.status = status.describe_state();
    alife.update = status.describe_update();
    alife.unmeasured = report.lists.is_none().then(|| String::from(Self::NO_PLAYER));
    alife.objects = Self::create_objects(&lists.objects);
    alife.squads = Self::create_squads(&lists.squads);
  }

  /// The online objects nearest the player, a row each, the nearest first.
  fn create_objects(objects: &[GameAlifeNearObject]) -> DeveloperTable {
    let mut table: DeveloperTable = DeveloperTable::new(vec![
      DeveloperTableColumn::number("id"),
      DeveloperTableColumn::text("section"),
      DeveloperTableColumn::text("name"),
      DeveloperTableColumn::number("m"),
      DeveloperTableColumn::number("since"),
    ]);

    for object in objects {
      table.push(vec![
        object.id.to_string(),
        object.section.clone(),
        object.name.clone(),
        format!("{:.1}", object.distance),
        object.since.to_string(),
      ]);
    }

    table
  }

  /// The squads with members online nearest the player, a row each, the nearest first.
  fn create_squads(squads: &[GameAlifeNearSquad]) -> DeveloperTable {
    let mut table: DeveloperTable = DeveloperTable::new(vec![
      DeveloperTableColumn::number("id"),
      DeveloperTableColumn::text("squad"),
      DeveloperTableColumn::number("online"),
      DeveloperTableColumn::number("of"),
      DeveloperTableColumn::text("smart"),
      DeveloperTableColumn::number("m"),
    ]);

    for squad in squads {
      table.push(vec![
        squad.id.to_string(),
        squad.name.clone(),
        squad.online.to_string(),
        squad.members.to_string(),
        squad.smart.clone().unwrap_or_else(|| String::from("-")),
        format!("{:.1}", squad.distance),
      ]);
    }

    table
  }
}
