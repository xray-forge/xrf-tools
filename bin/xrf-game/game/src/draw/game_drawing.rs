use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_game_objects::ObjectId;
use xrf_renderer::{RenderOverlay, RenderSelection, RenderSelectionTarget};

use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_colors::GameDrawColors;
use crate::draw::game_draw_kind::GameDrawKind;
use crate::draw::game_draw_lent::GameDrawLent;
use crate::draw::game_draw_overlays::GameDrawOverlays;
use crate::draw::game_drawn_graph::GameDrawnGraph;
use crate::read::draw::game_draw_read::GameDrawRead;
use crate::read::draw::game_draw_report::GameDrawReport;
use crate::read::game_panel_read::GamePanelRead;
use crate::render::game_draw_view::GameDrawView;
use crate::view::game_viewpoint::GameViewpoint;

/// What the developer's tools draw into the game's view, and the one sender of it. The outline of the object an open
/// panel shows is sent as it changes and cleared as it goes, never again while it stays. The overlays are sent only
/// when they differ from those last sent: the kinds drawn, built on the main thread from one snapshot read of the state
/// four times a second while any is drawn (none asked while none is); a mark of the outlined object where nothing
/// draws it (offline, held, or with no look); and the actor's marker while the view follows anything but the actor.
/// The level's volumes are the view's own helpers, switched as `volumes` turns, and a debug view is the renderer's own,
/// asked as the picture chosen changes. Nothing reaches the loop.
pub(crate) struct GameDrawing {
  /// The object last outlined, none while none is.
  selected: Option<ObjectId>,
  /// The overlays last sent, none before the first.
  sent: Vec<RenderOverlay>,
  /// The read of what the kinds drawn draw, one in flight at most.
  read: GamePanelRead<GameDrawRead>,
  /// The kinds the read in flight or last answered was asked for.
  asked: BTreeSet<GameDrawKind>,
  /// The kinds' overlays as built from the last report for the kinds drawn then; rebuilt only when either changes.
  built: Vec<RenderOverlay>,
  /// The kinds `built` was built for.
  built_for: BTreeSet<GameDrawKind>,
  /// The game graph's overlays for the level and graph they were built for, none before the first.
  graph: Option<GameDrawnGraph>,
  /// Whether the view was last asked to show the level's volumes.
  is_volumes_shown: bool,
  /// The picture the view was last asked to show.
  debug_view_shown: GameDebugView,
}

impl Default for GameDrawing {
  fn default() -> Self {
    Self {
      selected: None,
      sent: Vec::new(),
      read: GamePanelRead::every(Self::PERIOD),
      asked: BTreeSet::new(),
      built: Vec::new(),
      built_for: BTreeSet::new(),
      graph: None,
      is_volumes_shown: false,
      debug_view_shown: GameDebugView::Final,
    }
  }
}

impl GameDrawing {
  /// How long after one read the next may be asked: four times a second, as the A-Life panel reads.
  const PERIOD: Duration = Duration::from_millis(250);

  /// Sends `view` what `lent` makes of the outline, the level's volumes, the debug view and the overlays, each only
  /// where it changed
  /// since last sent, and asks the state for the kinds drawn once due.
  pub(crate) fn update(&mut self, view: &dyn GameDrawView, lent: &GameDrawLent<'_>) {
    self.select(view, lent);

    let is_volumes: bool = lent.kinds.contains(&GameDrawKind::Volumes);

    if is_volumes != self.is_volumes_shown {
      view.show_volumes(is_volumes, lent.settings);
      self.is_volumes_shown = is_volumes;
    }

    if lent.debug_view != self.debug_view_shown {
      view.show_debug_view(lent.debug_view.get_render(), lent.settings);
      self.debug_view_shown = lent.debug_view;
    }

    self.read_kinds(lent);

    let mut overlays: Vec<RenderOverlay> = self.built.clone();

    overlays.extend(Self::create_marks(lent));

    if overlays != self.sent {
      view.draw(overlays.clone());
      self.sent = overlays;
    }
  }

  /// Outlines the object `lent` outlines where it is not the one outlined, or clears the outline as it goes.
  fn select(&mut self, view: &dyn GameDrawView, lent: &GameDrawLent<'_>) {
    let selected: Option<ObjectId> = lent.outline.map(|outline| outline.id);

    if selected == self.selected {
      return;
    }

    view.select(selected.map(|id| RenderSelection {
      target: RenderSelectionTarget::Spawn { object: id.get_index() },
      color: GameDrawColors::SELECTION,
    }));
    self.selected = selected;
  }

  /// Asks the running game for what the kinds drawn draw, at once as they change, else once due, and builds their
  /// overlays as an answer comes or the kinds change; lets all of it go while none is drawn or no game runs.
  fn read_kinds(&mut self, lent: &GameDrawLent<'_>) {
    let kinds: BTreeSet<GameDrawKind> = lent
      .kinds
      .iter()
      .copied()
      .filter(|kind| *kind != GameDrawKind::Volumes)
      .collect();
    let Some(game_loop) = lent.game_loop.filter(|_| !kinds.is_empty()) else {
      self.read.let_go();
      self.asked.clear();
      self.built.clear();
      self.built_for.clear();

      return;
    };
    let now: Instant = lent.now;
    let read = || GameDrawRead { kinds: kinds.clone() };

    if kinds == self.asked {
      self.read.ask_if_due(game_loop, read(), now);
    } else {
      self.read.ask(game_loop, read(), now);
      self.asked = kinds.clone();
    }

    if self.read.poll(now) || kinds != self.built_for {
      self.built = self.build(&kinds);
      self.built_for = kinds;
    }
  }

  /// The overlays of `kinds` from the last report, in the order the kinds are listed; none before a report came.
  fn build(&mut self, kinds: &BTreeSet<GameDrawKind>) -> Vec<RenderOverlay> {
    let Some(report) = self.read.get_report() else {
      return Vec::new();
    };
    let mut overlays: Vec<RenderOverlay> = Vec::new();

    for kind in kinds {
      match kind {
        GameDrawKind::Squads => overlays.extend(GameDrawOverlays::draw_squads(&report.squads)),
        GameDrawKind::Smarts => overlays.extend(GameDrawOverlays::draw_smarts(&report.smarts)),
        GameDrawKind::Switch => overlays.extend(report.switch.iter().flat_map(GameDrawOverlays::draw_switch)),
        GameDrawKind::Graph => overlays.extend(Self::build_graph(&mut self.graph, report)),
        GameDrawKind::Volumes => {}
      }
    }

    overlays
  }

  /// The game graph's overlays on the level `report` shows, kept in `built` and built again only for another level or
  /// graph.
  fn build_graph(built: &mut Option<GameDrawnGraph>, report: &GameDrawReport) -> Vec<RenderOverlay> {
    let (Some(level), Some(graph)) = (report.level, report.graph.as_ref()) else {
      return Vec::new();
    };

    match built {
      Some(drawn) if drawn.is_of(level, graph) => drawn.overlays.clone(),
      _ => {
        let overlays: Vec<RenderOverlay> = GameDrawOverlays::draw_graph(graph, level);

        *built = Some(GameDrawnGraph {
          level,
          graph: Arc::clone(graph),
          overlays: overlays.clone(),
        });

        overlays
      }
    }
  }

  /// The marks `lent` asks for: the outlined object's where nothing draws it and a read placed it, then the actor's
  /// marker while the view follows anything else.
  fn create_marks(lent: &GameDrawLent<'_>) -> Vec<RenderOverlay> {
    let mut overlays: Vec<RenderOverlay> = Vec::new();

    if let Some(outline) = lent.outline
      && let Some(position) = outline.position
      && !lent.is_drawn(&outline)
    {
      overlays.extend(GameDrawOverlays::mark_undrawn(position));
    }

    if !lent.is_actor_followed
      && let Some(latest) = lent.latest
    {
      overlays.extend(GameDrawOverlays::mark_actor(GameViewpoint::get_actor_feet(latest)));
    }

    overlays
  }
}
