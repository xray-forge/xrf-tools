use std::time::{Duration, Instant};

use xrf_game_alife::AlifeStatus;
use xrf_game_developer::{
  DeveloperAlife, DeveloperAlifePanel, DeveloperAlifeRequest, DeveloperAnswerAge, DeveloperPanel, DeveloperTable,
  DeveloperTableColumn,
};
use xrf_game_objects::ObjectId;

use crate::console::commands::game_panel_commands::GamePanelCommands;
use crate::developer::game_panel_ask::GamePanelAsk;
use crate::developer::game_panel_context::GamePanelContext;
use crate::developer::game_panel_source::GamePanelSource;
use crate::read::alife::game_alife_lists::GameAlifeLists;
use crate::read::alife::game_alife_near_object::GameAlifeNearObject;
use crate::read::alife::game_alife_near_squad::GameAlifeNearSquad;
use crate::read::alife::game_alife_read::GameAlifeRead;
use crate::read::alife::game_alife_report::GameAlifeReport;
use crate::read::events::game_alife_event_reading::GameAlifeEventReading;
use crate::read::events::game_alife_events_reading::GameAlifeEventsReading;
use crate::read::events::game_alife_history::GameAlifeHistory;
use crate::read::game_panel_read::GamePanelRead;

/// Game side of the A-Life panel: loop reads at most four times a second while open, one in flight, turned into lines
/// and tables. Event rows are rebuilt only when the history grows, and a clicked row inspects its object.
pub(crate) struct GameAlifePanel {
  view: DeveloperAlifePanel,
  read: GamePanelRead<GameAlifeRead>,
  /// History event count when rows were last built; `None` without a game.
  events_told: Option<u64>,
  /// Object of each event row, in row order.
  event_objects: Vec<ObjectId>,
}

impl Default for GameAlifePanel {
  fn default() -> Self {
    Self {
      view: DeveloperAlifePanel::default(),
      read: GamePanelRead::every(Self::PERIOD),
      events_told: None,
      event_objects: Vec::new(),
    }
  }
}

impl GameAlifePanel {
  /// Minimum gap between reads: four a second.
  const PERIOD: Duration = Duration::from_millis(250);

  /// Rebuilds event rows from `history` when it grew, or clears them without a game; otherwise builds nothing.
  fn show_events(&mut self, history: Option<&GameAlifeHistory>) {
    let told: Option<u64> = history.map(GameAlifeHistory::get_told);

    if told == self.events_told {
      return;
    }

    let reading: Option<GameAlifeEventsReading> =
      history.map(|history| GameAlifeEventsReading::of(history, None, GameAlifeEventsReading::ROWS));
    let events: &[GameAlifeEventReading] = reading.as_ref().map_or(&[], |reading| reading.events.as_slice());

    self.view.get_alife_mut().events = Self::create_events(events);
    self.event_objects = events.iter().map(|event| event.object_id).collect();
    self.events_told = told;
  }

  /// Creates one row per event, newest first.
  fn create_events(events: &[GameAlifeEventReading]) -> DeveloperTable {
    let mut table: DeveloperTable = DeveloperTable::new(vec![
      DeveloperTableColumn::number("tick"),
      DeveloperTableColumn::number("id"),
      DeveloperTableColumn::text("event"),
    ]);

    for event in events {
      table.push(vec![
        event.tick.to_string(),
        event.object_id.to_string(),
        event.kind.describe(),
      ]);
    }

    table
  }

  pub(crate) fn get_view_mut(&mut self) -> &mut DeveloperAlifePanel {
    &mut self.view
  }

  /// Shows `report` in `alife`: status and last update as `AlifeStatus` says them, the console's lines, and object and
  /// squad tables, or why they are empty.
  fn show_report(alife: &mut DeveloperAlife, report: &GameAlifeReport) {
    let status: &AlifeStatus = &report.status;
    let lists: GameAlifeLists = report.lists.clone().unwrap_or_default();

    alife.status = status.describe_state();
    alife.update = status.describe_update();
    alife.unmeasured = report.lists.is_none().then(|| String::from(GameAlifeReport::NO_PLAYER));
    alife.objects = Self::create_objects(&lists.objects);
    alife.squads = Self::create_squads(&lists.squads);
  }

  /// Creates one row per online object near the player, nearest first.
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

  /// Creates one row per squad with online members near the player, nearest first.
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

impl GamePanelSource for GameAlifePanel {
  fn lend_view(&mut self) -> &mut dyn DeveloperPanel {
    self.get_view_mut()
  }

  /// Fills the panel: shows an arrived read, asks the next when due (not without a game), and shows the data's age.
  fn fill(&mut self, context: &GamePanelContext<'_>) {
    let now: Instant = context.now;

    self.show_events(context.alife_history);

    let alife: &mut DeveloperAlife = self.view.get_alife_mut();

    if self.read.poll(now)
      && let Some(report) = self.read.get_report()
    {
      Self::show_report(alife, report);
    }

    if let Some(game_loop) = context.game_loop {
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

  /// Drops the read in flight while shut.
  fn shut(&mut self) {
    self.read.let_go();
  }

  /// Takes clicked rows as console lines inspecting their objects.
  fn take_asks(&mut self) -> Vec<GamePanelAsk> {
    let asked: Vec<DeveloperAlifeRequest> = self.view.get_alife_mut().take_asked();
    let lists: Option<&GameAlifeLists> = self.read.get_report().and_then(|report| report.lists.as_ref());

    asked
      .into_iter()
      .filter_map(|ask| match ask {
        DeveloperAlifeRequest::Object(row) => lists?.objects.get(row).map(|object| object.id),
        DeveloperAlifeRequest::Squad(row) => lists?.squads.get(row).map(|squad| squad.id),
        DeveloperAlifeRequest::Event(row) => self.event_objects.get(row).copied(),
      })
      .map(|id| GamePanelAsk::Console(GamePanelCommands::create_inspect_line(id)))
      .collect()
  }
}
