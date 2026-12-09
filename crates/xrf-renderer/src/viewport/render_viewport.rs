use std::time::Instant;

use xrf_renderer_core::GraphOwner;

use crate::capture::capture_job::CaptureJob;
use crate::capture::record::record_job::RecordJob;
use crate::capture::sequence::sequence_job::SequenceJob;
use crate::contract::overlay::render_overlay::RenderOverlay;
use crate::contract::overlay::render_selection::RenderSelection;
use crate::contract::view::render_view_options::RenderViewOptions;
use crate::contract::viewport::render_rect::RenderRect;
use crate::contract::viewport::render_viewport_id::RenderViewportId;
use crate::contract::viewport::render_viewport_layout::RenderViewportLayout;
use crate::frame::readback::frame_capture::CaptureReply;
use crate::frame::timing::frame_statistics::FrameStatistics;
use crate::host::render_event_sink::RenderEventSink;
use crate::host::world::render_scene_id::RenderSceneId;
use crate::host::world::view::render_view_frame::RenderViewFrame;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::level::view::scene_view::SceneView;
use crate::viewport::capture::capture_in_flight::CaptureInFlight;
use crate::viewport::capture::pending_screenshot::PendingScreenshot;
use crate::viewport::pick::pending_pick::PendingPick;
use crate::viewport::pick::pick_in_flight::PickInFlight;
use crate::viewport::reported_reflex::ReportedReflex;
use crate::viewport::ui_overlay::viewport_ui_overlay::ViewportUiOverlay;
use crate::viewport::viewport_overlays::ViewportOverlays;
use crate::viewport::viewport_page::ViewportPage;
use crate::viewport::viewport_parts::ViewportParts;

mod render_viewport_jobs;
mod render_viewport_readbacks;
mod render_viewport_report;

/// One rectangle of a window drawn by the renderer, with what its world gave this frame and its page's channel. It owns
/// what its page asked of it: the captures, screenshots and picks waiting for a frame and on their way back, each taken
/// for a frame and put back where the frame could not draw it.
pub(crate) struct RenderViewport {
  id: RenderViewportId,
  /// The window it is drawn into.
  window: u64,
  /// Where the page last laid it out, or `None` before it has.
  layout: Option<RenderViewportLayout>,
  options: RenderViewOptions,
  overlays: ViewportOverlays,
  /// What of its level is selected, marked as it draws.
  selection: Option<RenderSelection>,
  /// Host UI overlay drawn over its window, with its GPU state.
  ui_overlay: ViewportUiOverlay,
  /// The scene it shows and its view of it, made once a GPU is there; a scene of models alone keeps showing the one it
  /// replaces while its successor loads.
  shown: Option<ShownView>,
  /// The scene it asks to show, where its camera stands and what lights it this frame, as its world answered.
  world: RenderViewFrame,
  /// Captures asked for, copied out of the next frames presented, one a frame in the order asked, and those copied,
  /// answered once they are back.
  captures: Vec<CaptureReply>,
  /// Screenshots asked for, drawn from the next frames, one a frame in the order asked; in flight with the captures.
  screenshots: Vec<PendingScreenshot>,
  captures_in_flight: Vec<CaptureInFlight>,
  /// The level map or cubemap it captures, drawn in place of its own frames until it ends.
  capture: Option<CaptureJob>,
  /// The sequence its own view draws, pacing the frames' clock until it ends.
  sequence: Option<SequenceJob>,
  /// Its recording, until the recorder goes.
  record: Option<RecordJob>,
  /// Picks asked for, drawn one a frame while a readback is free, and those drawn, answered once they are back.
  picks: Vec<PendingPick>,
  picks_in_flight: Vec<PickInFlight>,
  /// Frames drawn, which a pick's or capture's answer names its own by.
  frame: u64,
  /// Its camera on the GPU, made once a GPU is there.
  binding: Option<ViewBinding>,
  page: ViewportPage,
  statistics: FrameStatistics,
  /// What NVIDIA Reflex was doing as its frames were last noted, which its next report states.
  reflex: ReportedReflex,
}

/// The scene a viewport shows, and its own view of it.
struct ShownView {
  scene: RenderSceneId,
  view: SceneView,
}

impl RenderViewport {
  pub(crate) fn new(id: RenderViewportId, window: u64, sink: Box<dyn RenderEventSink>, now: Instant) -> Self {
    Self {
      id,
      window,
      layout: None,
      options: RenderViewOptions::default(),
      overlays: ViewportOverlays::default(),
      selection: None,
      ui_overlay: ViewportUiOverlay::default(),
      shown: None,
      world: RenderViewFrame::default(),
      captures: Vec::new(),
      screenshots: Vec::new(),
      captures_in_flight: Vec::new(),
      capture: None,
      sequence: None,
      record: None,
      picks: Vec::new(),
      picks_in_flight: Vec::new(),
      frame: 0,
      binding: None,
      page: ViewportPage::new(sink),
      statistics: FrameStatistics::new(now),
      reflex: ReportedReflex::default(),
    }
  }

  pub(crate) fn get_id(&self) -> RenderViewportId {
    self.id
  }

  /// The window it is drawn into.
  pub(crate) fn get_window(&self) -> u64 {
    self.window
  }

  /// Its page, and what it was last told.
  pub(crate) fn get_page(&self) -> &ViewportPage {
    &self.page
  }

  pub(crate) fn get_page_mut(&mut self) -> &mut ViewportPage {
    &mut self.page
  }

  /// Where the page last laid it out, none before it has.
  pub(crate) fn get_layout(&self) -> Option<&RenderViewportLayout> {
    self.layout.as_ref()
  }

  pub(crate) fn lay_out(&mut self, layout: RenderViewportLayout) {
    self.layout = Some(layout);
  }

  pub(crate) fn get_options(&self) -> &RenderViewOptions {
    &self.options
  }

  pub(crate) fn set_options(&mut self, options: RenderViewOptions) {
    self.options = options;
  }

  /// Returns the host UI overlay drawn over its window.
  pub(crate) fn get_ui_overlay(&self) -> &ViewportUiOverlay {
    &self.ui_overlay
  }

  pub(crate) fn get_ui_overlay_mut(&mut self) -> &mut ViewportUiOverlay {
    &mut self.ui_overlay
  }

  /// Sets its overlays, at once without a `scene`, else from the first frame showing `scene`.
  pub(crate) fn set_overlays(&mut self, overlays: Vec<RenderOverlay>, scene: Option<RenderSceneId>) {
    let shown: Option<RenderSceneId> = self.get_shown_scene();

    self.overlays.set(overlays, scene, shown);
  }

  /// The scenes it draws the skeletons of: the one it shows and the one it asks to show, where the overlays each is
  /// drawn with hold them.
  pub(crate) fn list_skeleton_scenes(&self) -> impl Iterator<Item = RenderSceneId> + '_ {
    [self.get_shown_scene(), self.world.scene]
      .into_iter()
      .flatten()
      .filter(|scene| self.overlays.has_skeleton(*scene))
  }

  /// Takes what of its level is selected from now on, none for nothing.
  pub(crate) fn select(&mut self, selection: Option<RenderSelection>) {
    self.selection = selection;
  }

  /// The scene it asks to show, where its camera stands and what lights it this frame, as its world answered.
  pub(crate) fn get_world(&self) -> &RenderViewFrame {
    &self.world
  }

  /// Takes what its world answered for this frame.
  pub(crate) fn follow_world(&mut self, world: RenderViewFrame) {
    self.world = world;
  }

  /// The scene it shows, none where it shows none.
  pub(crate) fn get_shown_scene(&self) -> Option<RenderSceneId> {
    self.shown.as_ref().map(|shown| shown.scene)
  }

  /// Its own view of the scene it shows, whether or not it captures.
  pub(crate) fn get_shown_view(&self) -> Option<&SceneView> {
    self.shown.as_ref().map(|shown| &shown.view)
  }

  pub(crate) fn get_shown_view_mut(&mut self) -> Option<&mut SceneView> {
    self.shown.as_mut().map(|shown| &mut shown.view)
  }

  /// Its camera on the GPU, once a frame made it.
  pub(crate) fn get_binding(&self) -> Option<&ViewBinding> {
    self.binding.as_ref()
  }

  /// Lets its camera on the GPU go with the GPU, made again by the next GPU's first frame.
  pub(crate) fn forget_binding(&mut self) {
    self.binding = None;
  }

  /// Takes it apart for readying its frame: what it is drawn with, and its own view, binding and capture to write.
  pub(crate) fn split(&mut self) -> ViewportParts<'_> {
    let (scene, view): (Option<RenderSceneId>, Option<&mut SceneView>) = match self.shown.as_mut() {
      Some(shown) => (Some(shown.scene), Some(&mut shown.view)),
      None => (None, None),
    };

    ViewportParts {
      options: &self.options,
      world: &self.world,
      overlays: &self.overlays,
      selection: self.selection.as_ref(),
      scene,
      view,
      binding: &mut self.binding,
      capture: self.capture.as_mut().filter(|capture| !capture.is_ended()),
    }
  }

  /// The view it draws and its camera's binding: its capture's while it captures, else its own.
  pub(crate) fn get_drawn_view(&self) -> Option<(RenderSceneId, &SceneView, &ViewBinding)> {
    let shown: &ShownView = self.shown.as_ref()?;

    match self.get_capture() {
      Some(capture) => capture.get_view().map(|(view, binding)| (shown.scene, view, binding)),
      None => Some((shown.scene, &shown.view, self.binding.as_ref()?)),
    }
  }

  /// The view it draws: its capture's while it captures, else its own.
  pub(crate) fn get_drawn_view_mut(&mut self) -> Option<&mut SceneView> {
    let Self { shown, capture, .. } = self;
    let own: &mut SceneView = &mut shown.as_mut()?.view;

    match capture.as_mut().filter(|capture| !capture.is_ended()) {
      Some(capture) => capture.get_scene_view_mut(),
      None => Some(own),
    }
  }

  /// Shows `scene` through its own `view`, with the overlays pending for it.
  pub(crate) fn show(&mut self, scene: RenderSceneId, view: SceneView) {
    self.leave_shown();
    self.shown = Some(ShownView { scene, view });
    self.overlays.show(scene);
  }

  /// Shows no scene.
  pub(crate) fn hide(&mut self) {
    self.leave_shown();
    self.shown = None;
  }

  /// Leaves the view it showed: the picks asked of it, drawn or still waiting, meet nothing, since what they were
  /// asked of is drawn no more, and what it captures stops.
  fn leave_shown(&mut self) {
    self.stop_capture("The viewport shows another scene than the capture was asked of");
    self.stop_sequence("The viewport shows another scene than the sequence was asked of");

    for entry in std::mem::take(&mut self.picks_in_flight) {
      entry.pick.miss(entry.frame);
    }

    self.answer_picks_unseen();
  }

  /// Where it is drawn in a window frame of the given size, or `None` when nothing of it shows.
  pub(crate) fn get_drawn_rect(&self, width: u32, height: u32) -> Option<RenderRect> {
    self.layout.as_ref().and_then(|layout| layout.rect.clip(width, height))
  }

  /// Device pixels per CSS pixel.
  pub(crate) fn get_scale(&self) -> f32 {
    self.layout.as_ref().map_or(1.0, |layout| layout.scale.max(0.1))
  }

  /// The viewport's height in CSS pixels, which drags are measured in.
  pub(crate) fn get_css_height(&self) -> f32 {
    self
      .layout
      .as_ref()
      .map_or(1.0, |layout| layout.rect.height as f32 / layout.scale.max(0.1))
  }

  /// Whose its passes are in a frame's graph: a part of its own, which its number keeps apart from the frame's.
  pub(crate) fn get_graph_owner(&self) -> GraphOwner {
    GraphOwner::View(self.id.0)
  }
}
