use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_collections::BTreeSet;
use xrf_game_objects::ObjectId;
use xrf_game_presentation::{GameCameraManager, GameDrawView};
use xrf_game_server::GamePanelRead;
use xrf_math::glam::Vec3;
use xrf_renderer_contract::{RenderOverlay, RenderSelection, RenderSelectionTarget};

use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_colors::GameDrawColors;
use crate::draw::game_draw_context::GameDrawContext;
use crate::draw::game_draw_kind::GameDrawKind;
use crate::draw::game_draw_overlays::GameDrawOverlays;
use crate::draw::game_drawn_graph::GameDrawnGraph;
use crate::draw::game_drawn_navigation::GameDrawnNavigation;
use crate::draw::game_drawn_volumes::GameDrawnVolumes;
use crate::read::draw::game_draw_read::GameDrawRead;
use crate::read::draw::game_draw_report::GameDrawReport;

/// Sender of the tools' drawings to the view, each only when it changed.
///
/// The overlays hold the drawn kinds, read from the state four times a second while any is drawn, a mark for an
/// outlined object that is not drawn, and the actor marker while the view follows something else. The view draws the
/// renderer debug views itself. Nothing changes the loop's state.
pub(crate) struct GameDrawing {
  /// Object last outlined.
  selected: Option<ObjectId>,
  /// Overlays last sent.
  sent: Vec<RenderOverlay>,
  /// Read of the drawn kinds, at most one in flight.
  read: GamePanelRead<GameDrawRead>,
  /// Kinds of the current or last read.
  asked: BTreeSet<GameDrawKind>,
  /// Overlays of the last report's kinds, rebuilt when the report or the kinds change.
  built: Vec<RenderOverlay>,
  /// Kinds `built` was built for.
  built_for: BTreeSet<GameDrawKind>,
  /// Cached game graph overlays.
  graph: Option<GameDrawnGraph>,
  /// Cached navigation mesh overlays.
  navigation: Option<GameDrawnNavigation>,
  /// Cached overlays of the level's volumes.
  volumes: Option<GameDrawnVolumes>,
  /// Debug view last sent.
  debug_view_shown: GameDebugView,
  /// Times the view was last told to lose its GPU.
  gpu_losses: u32,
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
      navigation: None,
      volumes: None,
      debug_view_shown: GameDebugView::Final,
      gpu_losses: 0,
    }
  }
}

impl GameDrawing {
  /// Minimum gap between reads: four a second.
  const PERIOD: Duration = Duration::from_millis(250);

  /// Sends `view` the outline, debug view and overlays that changed, and reads the drawn kinds when due.
  pub(crate) fn update(&mut self, view: &dyn GameDrawView, context: &GameDrawContext<'_>) {
    self.select(view, context);

    if context.debug_view != self.debug_view_shown {
      view.show_debug_view(context.debug_view.get_render(), context.settings);
      self.debug_view_shown = context.debug_view;
    }

    if context.gpu_losses != self.gpu_losses {
      view.lose_gpu();
      self.gpu_losses = context.gpu_losses;
    }

    self.read_kinds(context);

    let mut overlays: Vec<RenderOverlay> = self.built.clone();

    overlays.extend(Self::create_marks(context));

    if overlays != self.sent {
      view.draw(overlays.clone());
      self.sent = overlays;
    }
  }

  /// Outlines the object of `context` when it changed, or clears the outline.
  fn select(&mut self, view: &dyn GameDrawView, context: &GameDrawContext<'_>) {
    let selected: Option<ObjectId> = context.outline.map(|outline| outline.id);

    if selected == self.selected {
      return;
    }

    view.select(selected.map(|id| RenderSelection {
      target: RenderSelectionTarget::Spawn { object: id.get_index() },
      color: GameDrawColors::SELECTION,
    }));
    self.selected = selected;
  }

  /// Reads the drawn kinds, at once when they changed and else when due, and rebuilds their overlays.
  ///
  /// Everything is released when no kind is drawn or no game runs.
  fn read_kinds(&mut self, context: &GameDrawContext<'_>) {
    let kinds: BTreeSet<GameDrawKind> = context.kinds.clone();
    let Some(game_loop) = context.game_loop.filter(|_| !kinds.is_empty()) else {
      self.read.let_go();
      self.asked.clear();
      self.built.clear();
      self.built_for.clear();
      self.navigation = None;
      self.volumes = None;

      return;
    };
    let now: Instant = context.now;
    let read = || GameDrawRead { kinds: kinds.clone() };

    if kinds == self.asked {
      self.read.ask_if_due(game_loop, read(), now);
    } else {
      self.read.ask(game_loop, read(), now);
      self.asked = kinds.clone();
    }

    if self.read.poll(now) || kinds != self.built_for {
      self.built = self.build(&kinds, context.latest.map(|latest| latest.state.feet), context.eye);
      self.built_for = kinds;
    }
  }

  /// Builds the overlays of `kinds` from the last report in list order, with the player's feet at `feet` and the view
  /// drawn from `eye`; empty before a report.
  fn build(&mut self, kinds: &BTreeSet<GameDrawKind>, feet: Option<Vec3>, eye: Option<Vec3>) -> Vec<RenderOverlay> {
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
        GameDrawKind::Volumes => overlays.extend(Self::build_volumes(&mut self.volumes, report, eye)),
        GameDrawKind::Ladders => overlays.extend(GameDrawOverlays::draw_ladders(&report.ladders)),
        GameDrawKind::Paths => overlays.extend(GameDrawOverlays::draw_paths(&report.paths)),
        GameDrawKind::Falls => {
          overlays.extend(GameDrawOverlays::draw_falls(&report.falls));
          overlays.extend(GameDrawOverlays::draw_bodies(&report.bodies));
        }
        GameDrawKind::Projectiles => overlays.extend(GameDrawOverlays::draw_projectiles(&report.projectiles)),
        GameDrawKind::Navigation => overlays.extend(Self::build_navigation(&mut self.navigation, report, feet)),
      }
    }

    overlays
  }

  /// Returns the game graph overlays of `report`'s level, cached in `built` until the level or graph changes.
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

  /// Returns the navigation mesh overlays round `feet`, cached in `built` until the player walks on or the mesh
  /// changes.
  fn build_navigation(
    built: &mut Option<GameDrawnNavigation>,
    report: &GameDrawReport,
    feet: Option<Vec3>,
  ) -> Vec<RenderOverlay> {
    let (Some(mesh), Some(feet)) = (report.navigation.as_ref(), feet) else {
      return Vec::new();
    };

    let mut drawn: GameDrawnNavigation = built
      .take()
      .filter(|drawn| drawn.is_of(mesh))
      .unwrap_or_else(|| GameDrawnNavigation::new(mesh, feet));

    drawn.follow(feet);
    built.insert(drawn).overlays.clone()
  }

  /// Returns the overlays of the volumes round `eye`, cached in `built` until the view moves on, the level changes or
  /// somebody enters or leaves one.
  fn build_volumes(
    built: &mut Option<GameDrawnVolumes>,
    report: &GameDrawReport,
    eye: Option<Vec3>,
  ) -> Vec<RenderOverlay> {
    let (Some(volumes), Some(eye)) = (report.volumes.as_ref(), eye) else {
      return Vec::new();
    };
    let drawn: GameDrawnVolumes = built
      .take()
      .filter(|drawn| drawn.is_of(volumes, eye, &report.occupied))
      .unwrap_or_else(|| GameDrawnVolumes::new(volumes, eye, &report.occupied));

    built.insert(drawn).overlays.clone()
  }

  /// Creates the mark of an outlined object that is not drawn, once its position is known, and the actor marker while
  /// the view follows something else.
  fn create_marks(context: &GameDrawContext<'_>) -> Vec<RenderOverlay> {
    let mut overlays: Vec<RenderOverlay> = Vec::new();

    if let Some(outline) = context.outline
      && let Some(position) = outline.position
      && !context.is_drawn(&outline)
    {
      overlays.extend(GameDrawOverlays::mark_undrawn(position));
    }

    if !context.is_actor_view_target
      && let Some(latest) = context.latest
    {
      overlays.extend(GameDrawOverlays::mark_actor(GameCameraManager::get_actor_feet(latest)));
    }

    overlays
  }
}
