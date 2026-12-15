use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;
use std::sync::Mutex;

use xrf_game_devtools::{DevtoolsAlifePanel, DevtoolsGraphicsPanel, DevtoolsPanel, DevtoolsPanelKind};
use xrf_game_settings::{GameSettings, GameSettingsStore};

use crate::render::game_frame_times::GameFrameTimes;
use crate::tests::fixtures::create_lent;
use crate::tools::devtools::game_panel_ask::GamePanelAsk;
use crate::tools::devtools::game_panel_context::GamePanelContext;
use crate::tools::devtools::game_panel_source::GamePanelSource;
use crate::tools::devtools::game_panel_sources::GamePanelSources;

/// Source double that writes each call into a shared journal and asks one console line once.
struct JournalSource {
  view: Box<dyn DevtoolsPanel>,
  journal: Rc<RefCell<Vec<String>>>,
  asks: Vec<GamePanelAsk>,
}

impl JournalSource {
  fn new(view: Box<dyn DevtoolsPanel>, journal: &Rc<RefCell<Vec<String>>>) -> Self {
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
  fn lend_view(&mut self) -> &mut dyn DevtoolsPanel {
    self.view.as_mut()
  }

  fn fill(&mut self, _: &GamePanelContext<'_>) {
    self.write("fill");
  }

  fn shut(&mut self) {
    self.write("shut");
  }

  fn take_asks(&mut self) -> Vec<GamePanelAsk> {
    std::mem::take(&mut self.asks)
  }
}

/// Creates a journal source per panel, in kind order, writing into `journal`.
fn create_journaled(journal: &Rc<RefCell<Vec<String>>>) -> GamePanelSources {
  GamePanelSources::of(vec![
    Box::new(JournalSource::new(Box::new(DevtoolsGraphicsPanel::default()), journal)),
    Box::new(JournalSource::new(Box::new(DevtoolsAlifePanel::default()), journal)),
  ])
}

/// Fills `sources` as a build with `open` would.
fn fill(sources: &mut GamePanelSources, open: &BTreeSet<DevtoolsPanelKind>) {
  let store: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());

  sources.fill(open, &create_lent(&store, &frame_times));
}

/// Returns the kinds of views `sources` lends a build with `open`, in lend order.
fn lend_kinds(sources: &mut GamePanelSources, open: &BTreeSet<DevtoolsPanelKind>) -> Vec<DevtoolsPanelKind> {
  sources.get_views_mut(open).iter().map(|view| view.get_kind()).collect()
}

#[test]
fn registers_a_source_for_each_panel_once_in_their_order() {
  let mut sources: GamePanelSources = GamePanelSources::default();

  assert_eq!(
    lend_kinds(&mut sources, &BTreeSet::from(DevtoolsPanelKind::ALL)),
    DevtoolsPanelKind::ALL
  );
}

#[test]
fn lends_the_views_of_the_open_panels_only() {
  let mut sources: GamePanelSources = GamePanelSources::default();

  assert_eq!(
    lend_kinds(&mut sources, &BTreeSet::from([DevtoolsPanelKind::Alife])),
    [DevtoolsPanelKind::Alife]
  );
  assert!(lend_kinds(&mut sources, &BTreeSet::new()).is_empty());
}

#[test]
fn fills_the_open_panels_and_shuts_the_others_each_build() {
  let journal: Rc<RefCell<Vec<String>>> = Rc::default();
  let mut sources: GamePanelSources = create_journaled(&journal);

  fill(&mut sources, &BTreeSet::from([DevtoolsPanelKind::Alife]));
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
