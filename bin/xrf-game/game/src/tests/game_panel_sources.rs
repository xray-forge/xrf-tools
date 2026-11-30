use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;
use std::sync::Mutex;
use std::time::Instant;

use xrf_game_developer::{DeveloperAlifePanel, DeveloperGraphicsPanel, DeveloperPanel, DeveloperPanelKind};
use xrf_game_settings::{GameSettings, GameSettingsStore};

use crate::developer::game_panel_ask::GamePanelAsk;
use crate::developer::game_panel_lent::GamePanelLent;
use crate::developer::game_panel_source::GamePanelSource;
use crate::developer::game_panel_sources::GamePanelSources;
use crate::draw::game_debug_view::GameDebugView;
use crate::render::game_frame_times::GameFrameTimes;
use crate::tests::fixtures::{ACTOR_VIEW, NOTHING_DRAWN, StillView};

/// A source that writes what it is asked to do into a shared journal, and asks one console line once.
struct JournalSource {
  view: Box<dyn DeveloperPanel>,
  journal: Rc<RefCell<Vec<String>>>,
  asks: Vec<GamePanelAsk>,
}

impl JournalSource {
  fn new(view: Box<dyn DeveloperPanel>, journal: &Rc<RefCell<Vec<String>>>) -> Self {
    let name: &str = view.get_kind().get_name();

    Self {
      asks: vec![GamePanelAsk::Console(format!("{name} ask"))],
      view,
      journal: Rc::clone(journal),
    }
  }

  fn write(&self, what: &str) {
    self
      .journal
      .borrow_mut()
      .push(format!("{} {what}", self.view.get_kind().get_name()));
  }
}

impl GamePanelSource for JournalSource {
  fn lend_view(&mut self) -> &mut dyn DeveloperPanel {
    self.view.as_mut()
  }

  fn fill(&mut self, _: &GamePanelLent<'_>) {
    self.write("fill");
  }

  fn shut(&mut self) {
    self.write("shut");
  }

  fn take_asks(&mut self) -> Vec<GamePanelAsk> {
    std::mem::take(&mut self.asks)
  }
}

/// A journal source for each panel, in their kinds' order, writing into `journal`.
fn create_journaled(journal: &Rc<RefCell<Vec<String>>>) -> GamePanelSources {
  GamePanelSources::of(vec![
    Box::new(JournalSource::new(Box::new(DeveloperGraphicsPanel::default()), journal)),
    Box::new(JournalSource::new(Box::new(DeveloperAlifePanel::default()), journal)),
  ])
}

/// Fills `sources` as a build with `open` would.
fn fill(sources: &mut GamePanelSources, open: &BTreeSet<DeveloperPanelKind>) {
  let store: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());

  sources.fill(
    open,
    &GamePanelLent {
      settings: &store,
      frame_times: &frame_times,
      weather_view: &StillView,
      pick_view: &StillView,
      sound_view: &StillView,
      audio: None,
      game_loop: None,
      weather: None,
      frame_report: None,
      click: None,
      inspected: None,
      viewpoint: &ACTOR_VIEW,
      is_window_input: true,
      drawn: &NOTHING_DRAWN,
      debug_view: GameDebugView::Final,
      process_memory: None,
      now: Instant::now(),
    },
  );
}

/// The kinds of the views `sources` lends a build with `open`, in the order lent.
fn lend_kinds(sources: &mut GamePanelSources, open: &BTreeSet<DeveloperPanelKind>) -> Vec<DeveloperPanelKind> {
  sources.get_views_mut(open).iter().map(|view| view.get_kind()).collect()
}

#[test]
fn registers_a_source_for_each_panel_once_in_their_order() {
  let mut sources: GamePanelSources = GamePanelSources::default();

  assert_eq!(
    lend_kinds(&mut sources, &BTreeSet::from(DeveloperPanelKind::ALL)),
    DeveloperPanelKind::ALL
  );
}

#[test]
fn lends_the_views_of_the_open_panels_only() {
  let mut sources: GamePanelSources = GamePanelSources::default();

  assert_eq!(
    lend_kinds(&mut sources, &BTreeSet::from([DeveloperPanelKind::Alife])),
    [DeveloperPanelKind::Alife]
  );
  assert!(lend_kinds(&mut sources, &BTreeSet::new()).is_empty());
}

#[test]
fn fills_the_open_panels_and_shuts_the_others_each_build() {
  let journal: Rc<RefCell<Vec<String>>> = Rc::default();
  let mut sources: GamePanelSources = create_journaled(&journal);

  fill(&mut sources, &BTreeSet::from([DeveloperPanelKind::Alife]));
  fill(&mut sources, &BTreeSet::new());

  assert_eq!(
    *journal.borrow(),
    ["graphics shut", "alife fill", "graphics shut", "alife shut"]
  );
}

#[test]
fn hands_over_what_each_panel_asked_once_open_or_not() {
  let journal: Rc<RefCell<Vec<String>>> = Rc::default();
  let mut sources: GamePanelSources = create_journaled(&journal);

  assert_eq!(
    sources.take_asks(),
    [
      GamePanelAsk::Console(String::from("graphics ask")),
      GamePanelAsk::Console(String::from("alife ask"))
    ]
  );
  assert!(sources.take_asks().is_empty(), "taken once");
}
