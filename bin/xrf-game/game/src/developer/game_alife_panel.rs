use std::time::{Duration, Instant};

use xrf_game_alife::AlifeStatus;
use xrf_game_developer::{
  DeveloperAlife, DeveloperAlifeAsk, DeveloperAlifePanel, DeveloperAnswerAge, DeveloperPanel, DeveloperTable,
  DeveloperTableColumn,
};
use xrf_game_objects::ObjectId;

use crate::console::commands::game_panel_commands::GamePanelCommands;
use crate::developer::game_panel_ask::GamePanelAsk;
use crate::developer::game_panel_lent::GamePanelLent;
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

/// The game's side of the A-Life panel: its read of the running game, asked four times a second at most and only
/// while the panel is open, one in flight, and the panel's lines and tables made from each answer as it comes; the
/// newest events of A-Life's history the running game keeps, made again only once something new was told; a row
/// clicked inspects its object.
pub(crate) struct GameAlifePanel {
  view: DeveloperAlifePanel,
  read: GamePanelRead<GameAlifeRead>,
  /// How many events the history had been told as its rows were last made, none while they show no game's.
  events_told: Option<u64>,
  /// The object of each event row, in the rows' order.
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
  /// How long after one read the next may be asked: four times a second.
  const PERIOD: Duration = Duration::from_millis(250);

  /// Makes the event rows again from `history` where it was told something since they were made, or empties them where
  /// no game runs; else leaves them, so a build with nothing new makes nothing.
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

  /// The events told, a row each, in the order given: the newest first.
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

  /// Shows `report` in `alife`: the status and the last update as `AlifeStatus` says them, the console's own lines, and
  /// the objects and squads as tables, or why there are none where nothing could be measured from the player.
  fn show_report(alife: &mut DeveloperAlife, report: &GameAlifeReport) {
    let status: &AlifeStatus = &report.status;
    let lists: GameAlifeLists = report.lists.clone().unwrap_or_default();

    alife.status = status.describe_state();
    alife.update = status.describe_update();
    alife.unmeasured = report.lists.is_none().then(|| String::from(GameAlifeReport::NO_PLAYER));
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

impl GamePanelSource for GameAlifePanel {
  fn lend_view(&mut self) -> &mut dyn DeveloperPanel {
    self.get_view_mut()
  }

  /// Fills the panel at the lent clock: takes the answer of the read in flight where it came and shows it, asks the
  /// lent loop the next read once due, none while no game runs, and tells how fresh what it shows is.
  fn fill(&mut self, lent: &GamePanelLent<'_>) {
    let now: Instant = lent.now;

    self.show_events(lent.alife_history);

    let alife: &mut DeveloperAlife = self.view.get_alife_mut();

    if self.read.poll(now)
      && let Some(report) = self.read.get_report()
    {
      Self::show_report(alife, report);
    }

    if let Some(game_loop) = lent.game_loop {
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
  fn shut(&mut self) {
    self.read.let_go();
  }

  /// Each row clicked as the console line inspecting its object, found in the report or the history the rows were made
  /// from.
  fn take_asks(&mut self) -> Vec<GamePanelAsk> {
    let asked: Vec<DeveloperAlifeAsk> = self.view.get_alife_mut().take_asked();
    let lists: Option<&GameAlifeLists> = self.read.get_report().and_then(|report| report.lists.as_ref());

    asked
      .into_iter()
      .filter_map(|ask| match ask {
        DeveloperAlifeAsk::Object(row) => lists?.objects.get(row).map(|object| object.id),
        DeveloperAlifeAsk::Squad(row) => lists?.squads.get(row).map(|squad| squad.id),
        DeveloperAlifeAsk::Event(row) => self.event_objects.get(row).copied(),
      })
      .map(|id| GamePanelAsk::Console(GamePanelCommands::create_inspect_line(id)))
      .collect()
  }
}
