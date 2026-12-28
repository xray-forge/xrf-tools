use xrf_collections::BTreeSet;
use xrf_game_devtools::DevtoolsPanelKind;
use xrf_game_server::GameObjectReference;

use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_kind::GameDrawKind;

/// Developer presentation state: open panels, inspected object, tools mode, drawn kinds and debug view.
///
/// The commands `panel`, `inspect`, `tools`, `draw`, `view debug` and `lose_gpu` set it. Nothing is saved, so a
/// forgotten drawing or debug view never reaches the next run.
#[derive(Debug, Default)]
pub(crate) struct GamePanels {
  open: BTreeSet<DevtoolsPanelKind>,
  /// Last inspected object; `None` before the first.
  inspected: Option<GameObjectReference>,
  is_tools: bool,
  /// Whether the drawer is open, copied from the layer.
  is_drawer_open: bool,
  /// Drawn kinds, none at start.
  drawn: BTreeSet<GameDrawKind>,
  /// Debug view, normal at start.
  debug_view: GameDebugView,
  /// Times the GPU was to be lost on purpose.
  gpu_losses: u32,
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

  /// Has the view lose its GPU at the next build.
  pub(crate) fn lose_gpu(&mut self) {
    self.gpu_losses = self.gpu_losses.wrapping_add(1);
  }

  /// Returns the times the GPU was to be lost.
  pub(crate) fn count_gpu_losses(&self) -> u32 {
    self.gpu_losses
  }

  /// Describes the tools' changes to the view, for notes beside measurements: `Drawing: squads, switch` and
  /// `Debug view: albedo`.
  ///
  /// Empty when the view is unchanged.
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

  /// Shuts the panels in `closed`, whose close buttons were clicked.
  pub(crate) fn close(&mut self, closed: impl IntoIterator<Item = DevtoolsPanelKind>) {
    for kind in closed {
      self.shut(kind);
    }
  }

  /// Returns the last inspected object, kept while the inspector is shut.
  pub(crate) fn get_inspected(&self) -> Option<&GameObjectReference> {
    self.inspected.as_ref()
  }

  /// Returns whether tools mode is on, which shows the menu bar and holds input in the layer.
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

  /// Stores the drawer's open state from the layer.
  pub(crate) fn set_drawer_open(&mut self, is_drawer_open: bool) {
    self.is_drawer_open = is_drawer_open;
  }

  /// Sets the inspected object to `target` and opens the inspector, which finds the id of one that is named.
  pub(crate) fn inspect(&mut self, target: GameObjectReference) {
    self.inspected = Some(target);
    self.open(DevtoolsPanelKind::Inspector);
  }
}
