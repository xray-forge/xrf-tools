use std::collections::BTreeSet;

use xrf_game_devtools::DevtoolsPanelKind;
use xrf_game_objects::ObjectId;

use crate::tools::draw::game_debug_view::GameDebugView;
use crate::tools::draw::game_draw_kind::GameDrawKind;

/// Developer presentation state: open panels, inspected object, tools mode, drawn kinds and debug view, set by `panel`,
/// `inspect`, `tools`, `draw` and `debug_view` and by close buttons. The drawer's open state is mirrored here for every
/// layer context reader. Nothing is saved, so a forgotten drawing or debug view never reaches the next run.
#[derive(Debug, Default)]
pub(crate) struct GamePanels {
  open: BTreeSet<DevtoolsPanelKind>,
  /// Object last asked to inspect; `None` before the first.
  inspected: Option<ObjectId>,
  is_tools: bool,
  /// Whether the drawer is open, as the layer last saw it.
  is_drawer_open: bool,
  /// Drawn kinds, none at start.
  drawn: BTreeSet<GameDrawKind>,
  /// Debug view, normal at start.
  debug_view: GameDebugView,
}

impl GamePanels {
  /// Returns the drawn kinds.
  pub(crate) fn get_drawn(&self) -> &BTreeSet<GameDrawKind> {
    &self.drawn
  }

  /// Sets whether `kind` is drawn.
  pub(crate) fn set_drawn(&mut self, kind: GameDrawKind, is_drawn: bool) {
    if is_drawn {
      self.drawn.insert(kind);
    } else {
      self.drawn.remove(&kind);
    }
  }

  /// Returns the debug view.
  pub(crate) fn get_debug_view(&self) -> GameDebugView {
    self.debug_view
  }

  /// Shows `view`.
  pub(crate) fn set_debug_view(&mut self, view: GameDebugView) {
    self.debug_view = view;
  }

  /// Describes tool changes to the view, so measurements note them: drawings as `Drawing: squads, switch` and the debug
  /// view as `Debug view: ai_links`. Empty when the view is unchanged.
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

  pub(crate) fn get_open(&self) -> &BTreeSet<DevtoolsPanelKind> {
    &self.open
  }

  pub(crate) fn is_open(&self, kind: DevtoolsPanelKind) -> bool {
    self.open.contains(&kind)
  }

  /// Opens `kind`.
  pub(crate) fn open(&mut self, kind: DevtoolsPanelKind) {
    self.open.insert(kind);
  }

  /// Shuts `kind`.
  pub(crate) fn shut(&mut self, kind: DevtoolsPanelKind) {
    self.open.remove(&kind);
  }

  /// Shuts panels in `closed`, as their close buttons did.
  pub(crate) fn close(&mut self, closed: impl IntoIterator<Item = DevtoolsPanelKind>) {
    for kind in closed {
      self.shut(kind);
    }
  }

  /// Returns the inspected object, kept while the inspector is shut.
  pub(crate) fn get_inspected(&self) -> Option<ObjectId> {
    self.inspected
  }

  /// Returns whether tools mode is on: menu bar shown, input held by the layer.
  pub(crate) fn is_tools(&self) -> bool {
    self.is_tools
  }

  /// Sets tools mode.
  pub(crate) fn set_tools(&mut self, is_tools: bool) {
    self.is_tools = is_tools;
  }

  /// Returns whether the drawer is open.
  pub(crate) fn is_drawer_open(&self) -> bool {
    self.is_drawer_open
  }

  /// Records the drawer's open state from the layer.
  pub(crate) fn set_drawer_open(&mut self, is_drawer_open: bool) {
    self.is_drawer_open = is_drawer_open;
  }

  /// Inspects object `id`, opening the inspector.
  pub(crate) fn inspect(&mut self, id: ObjectId) {
    self.inspected = Some(id);
    self.open(DevtoolsPanelKind::Inspector);
  }
}
