use std::collections::BTreeSet;

use xrf_game_developer::DeveloperPanelKind;
use xrf_game_objects::ObjectId;

use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_kind::GameDrawKind;

/// Which of the developer layer's panels the game holds open, which object the inspector shows, whether tools mode is
/// on, what the tools draw into the view and which picture it shows: set by the console's `panel`, `inspect`, `tools`,
/// `draw` and `debug_view` commands, lent to each line as the settings are, and let go of as a window's close button
/// shuts one. Whether the console's drawer is open is the developer layer's own, mirrored here as it turns so every
/// reader of the layer context sees it. Forgotten at exit, so a drawing or a debug view forgotten on never reaches the
/// next run.
#[derive(Debug, Default)]
pub(crate) struct GamePanels {
  open: BTreeSet<DeveloperPanelKind>,
  /// The object last asked to inspect, none before the first.
  inspected: Option<ObjectId>,
  is_tools: bool,
  /// Whether the console's drawer is open, as the developer layer last took an event.
  is_drawer_open: bool,
  /// The kinds drawn into the view, none at start.
  drawn: BTreeSet<GameDrawKind>,
  /// The picture the view shows, the normal one at start.
  debug_view: GameDebugView,
}

impl GamePanels {
  /// The kinds drawn into the view.
  pub(crate) fn get_drawn(&self) -> &BTreeSet<GameDrawKind> {
    &self.drawn
  }

  /// Draws `kind` into the view, or stops drawing it, by `is_drawn`.
  pub(crate) fn set_drawn(&mut self, kind: GameDrawKind, is_drawn: bool) {
    if is_drawn {
      self.drawn.insert(kind);
    } else {
      self.drawn.remove(&kind);
    }
  }

  /// The picture the view shows.
  pub(crate) fn get_debug_view(&self) -> GameDebugView {
    self.debug_view
  }

  /// Shows `view` in place of the picture shown before.
  pub(crate) fn set_debug_view(&mut self, view: GameDebugView) {
    self.debug_view = view;
  }

  /// What the tools change of the view, a line each, so a measured run says it: what is drawn into it, as `Drawing:
  /// squads, switch`, and the debug view shown in place of the normal picture, as `Debug view: ai_links`; none while
  /// the view is drawn as it plays.
  pub(crate) fn describe_drawn(&self) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();

    if !self.drawn.is_empty() {
      let names: Vec<&str> = self.drawn.iter().map(|kind| kind.get_name()).collect();

      lines.push(format!("Drawing: {}", names.join(", ")));
    }

    if self.debug_view != GameDebugView::Final {
      lines.push(format!("Debug view: {}", self.debug_view.get_name()));
    }

    lines
  }

  pub(crate) fn get_open(&self) -> &BTreeSet<DeveloperPanelKind> {
    &self.open
  }

  pub(crate) fn is_open(&self, kind: DeveloperPanelKind) -> bool {
    self.open.contains(&kind)
  }

  /// Opens `kind`, open already or not.
  pub(crate) fn open(&mut self, kind: DeveloperPanelKind) {
    self.open.insert(kind);
  }

  /// Shuts `kind`, shut already or not.
  pub(crate) fn shut(&mut self, kind: DeveloperPanelKind) {
    self.open.remove(&kind);
  }

  /// Shuts each of `closed`, as their windows' close buttons did.
  pub(crate) fn close(&mut self, closed: impl IntoIterator<Item = DeveloperPanelKind>) {
    for kind in closed {
      self.shut(kind);
    }
  }

  /// The object the inspector shows, none before the first inspected; kept while the inspector is shut.
  pub(crate) fn get_inspected(&self) -> Option<ObjectId> {
    self.inspected
  }

  /// Whether tools mode is on: the bar's strip shows, and the layer has the keyboard and the mouse.
  pub(crate) fn is_tools(&self) -> bool {
    self.is_tools
  }

  /// Turns tools mode on or off.
  pub(crate) fn set_tools(&mut self, is_tools: bool) {
    self.is_tools = is_tools;
  }

  /// Whether the console's drawer is open.
  pub(crate) fn is_drawer_open(&self) -> bool {
    self.is_drawer_open
  }

  /// Marks the console's drawer open or shut, as the developer layer turned it.
  pub(crate) fn set_drawer_open(&mut self, is_drawer_open: bool) {
    self.is_drawer_open = is_drawer_open;
  }

  /// Shows object `id` in the inspector, opening it.
  pub(crate) fn inspect(&mut self, id: ObjectId) {
    self.inspected = Some(id);
    self.open(DeveloperPanelKind::Inspector);
  }
}
