use std::time::{Duration, Instant};

use xrf_renderer_contract::{
  RenderEventSink, RenderOverlay, RenderRect, RenderSceneId, RenderSelection, RenderTextureFiltering, RenderViewFrame,
  RenderViewOptions, RenderViewportId, RenderViewportLayout,
};

use crate::capture::capture_job::CaptureJob;
use crate::capture::object::object_capture_look::ObjectCaptureLook;
use crate::capture::object::object_shot::ObjectShot;
use crate::capture::record::record_job::RecordJob;
use crate::capture::sequence::sequence_job::SequenceJob;
use crate::frame::readback::frame_capture::CaptureReply;
use crate::frame::timing::frame_statistics::FrameStatistics;
use crate::frame::view_id::ViewId;
use crate::pass::view::view_binding::ViewBinding;
use crate::view::scene_view::SceneView;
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

/// Rectangle of a window drawn by the renderer, with the world's data for this frame and the page's channel.
///
/// It owns the captures, screenshots and picks its page requested, both waiting and in flight. Each is taken for a
/// frame and returned if the frame could not draw it.
pub(crate) struct RenderViewport {
  id: RenderViewportId,
  /// Key of the window it is drawn into.
  window: u64,
  /// Latest layout sent by the page, or `None` before the first.
  layout: Option<RenderViewportLayout>,
  options: RenderViewOptions,
  overlays: ViewportOverlays,
  /// Selected part of the level, marked when drawn.
  selection: Option<RenderSelection>,
  /// Host UI overlay drawn over its window, with its GPU state.
  ui_overlay: ViewportUiOverlay,
  /// Scene shown and the view of it, created once a GPU runs.
  ///
  /// A scene of models only keeps the previous one shown while it loads.
  shown: Option<ShownView>,
  /// View kept between scenes for its GPU resources, while no scene is shown.
  resting: Option<RestingView>,
  /// World's answer for this frame: the requested scene, the camera and the lighting.
  world: RenderViewFrame,
  /// Captures waiting for the next presented frames, taken one a frame in order, and those in flight.
  captures: Vec<CaptureReply>,
  /// Screenshots waiting for the next frames, taken one a frame in order; in flight with the captures.
  screenshots: Vec<PendingScreenshot>,
  captures_in_flight: Vec<CaptureInFlight>,
  /// Running capture of a level map or an object, drawn beside the viewport's own frames.
  capture: Option<CaptureJob>,
  /// Running sequence, drawn by the viewport's own view, which sets the frames' clock.
  sequence: Option<SequenceJob>,
  /// Running recording, until its receiver is dropped.
  record: Option<RecordJob>,
  /// Picks waiting to be drawn, one a frame while a readback is free, and those in flight.
  picks: Vec<PendingPick>,
  picks_in_flight: Vec<PickInFlight>,
  /// Number of frames drawn, which identifies the frame of a pick or capture in its reply.
  frame: u64,
  /// Camera's GPU binding, created once a GPU runs.
  binding: Option<ViewBinding>,
  page: ViewportPage,
  statistics: FrameStatistics,
  /// State of NVIDIA Reflex as of the last recorded frames, for the next report.
  reflex: ReportedReflex,
}

/// Scene shown by a viewport and the viewport's own view of it.
struct ShownView {
  scene: RenderSceneId,
  view: Box<SceneView>,
}

/// View that shows no scene and only keeps the resources of the last one that did, and when it began to.
struct RestingView {
  view: Box<SceneView>,
  since: Instant,
}

impl RenderViewport {
  /// Longest a view is kept for the next scene: longer than a level takes to load, so a viewport left without a scene
  /// frees its memory.
  const REST_MOST: Duration = Duration::from_secs(60);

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
      resting: None,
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

  /// Returns the key of the window it is drawn into.
  pub(crate) fn get_window(&self) -> u64 {
    self.window
  }

  /// Returns its page and what was last sent to it.
  pub(crate) fn get_page(&self) -> &ViewportPage {
    &self.page
  }

  pub(crate) fn get_page_mut(&mut self) -> &mut ViewportPage {
    &mut self.page
  }

  /// Returns the latest layout sent by the page, or `None` before the first.
  pub(crate) fn get_layout(&self) -> Option<&RenderViewportLayout> {
    self.layout.as_ref()
  }

  pub(crate) fn lay_out(&mut self, layout: RenderViewportLayout) {
    self.layout = Some(layout);
  }

  pub(crate) fn get_options(&self) -> &RenderViewOptions {
    &self.options
  }

  /// Sets the options to draw with; for an object shown live, its capture look replaces them.
  ///
  /// An object that cannot be viewed live is logged, and the viewport keeps its own camera and options.
  pub(crate) fn set_options(&mut self, mut options: RenderViewOptions) {
    if let Some(object) = options.asset.object.take() {
      match ObjectShot::require_viewer(&object) {
        Ok(()) => options = ObjectCaptureLook::create_live(&object, &options),
        Err(error) => log::warn!("Viewport {} cannot show its object live: {error}", self.id),
      }
    }

    self.options = options;
  }

  /// Returns the host UI overlay drawn over its window.
  pub(crate) fn get_ui_overlay(&self) -> &ViewportUiOverlay {
    &self.ui_overlay
  }

  pub(crate) fn get_ui_overlay_mut(&mut self) -> &mut ViewportUiOverlay {
    &mut self.ui_overlay
  }

  /// Sets the overlays, at once without a `scene`, otherwise from the first frame that shows `scene`.
  pub(crate) fn set_overlays(&mut self, overlays: Vec<RenderOverlay>, scene: Option<RenderSceneId>) {
    let shown: Option<RenderSceneId> = self.get_shown_scene();

    self.overlays.set(overlays, scene, shown);
  }

  /// Lists the scenes whose skeletons it draws, out of the scene shown and the one requested, as their overlays ask.
  pub(crate) fn list_skeleton_scenes(&self) -> impl Iterator<Item = RenderSceneId> + '_ {
    [self.get_shown_scene(), self.world.scene]
      .into_iter()
      .flatten()
      .filter(|scene| self.overlays.has_skeleton(*scene))
  }

  /// Sets the selected part of the level, or clears the selection with `None`.
  pub(crate) fn select(&mut self, selection: Option<RenderSelection>) {
    self.selection = selection;
  }

  /// Returns the world's answer for this frame: the requested scene, the camera and the lighting.
  pub(crate) fn get_world(&self) -> &RenderViewFrame {
    &self.world
  }

  /// Sets the world's answer for this frame.
  pub(crate) fn follow_world(&mut self, world: RenderViewFrame) {
    self.world = world;
  }

  /// Returns the scene shown, if any.
  pub(crate) fn get_shown_scene(&self) -> Option<RenderSceneId> {
    self.shown.as_ref().map(|shown| shown.scene)
  }

  /// Returns the viewport's own view of the scene shown, whether or not it captures.
  pub(crate) fn get_shown_view(&self) -> Option<&SceneView> {
    self.shown.as_ref().map(|shown| &*shown.view)
  }

  pub(crate) fn get_shown_view_mut(&mut self) -> Option<&mut SceneView> {
    self.shown.as_mut().map(|shown| &mut *shown.view)
  }

  /// Returns the camera's GPU binding, once a frame created it.
  pub(crate) fn get_binding(&self) -> Option<&ViewBinding> {
    self.binding.as_ref()
  }

  /// Drops the camera's GPU binding together with its GPU; the next GPU's first frame recreates it.
  pub(crate) fn forget_binding(&mut self) {
    self.binding = None;
  }

  /// Splits the viewport for readying its frame: the inputs to read, and its view, binding and capture to write.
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

  /// Returns view `id` with its scene and its camera's GPU binding, once a frame created them.
  pub(crate) fn get_view(&self, id: ViewId) -> Option<(RenderSceneId, &SceneView, &ViewBinding)> {
    let ShownView { scene, view }: &ShownView = self.shown.as_ref()?;

    match id {
      ViewId::Own(_) => Some((*scene, view, self.binding.as_ref()?)),
      ViewId::Capture(_) => self
        .get_capture()?
        .get_view()
        .map(|(view, binding)| (*scene, view, binding)),
    }
  }

  /// Returns the texture filtering of view `id` when it shows or captures an object, or `None` to use the renderer's.
  pub(crate) fn get_texture_filtering(&self, id: ViewId) -> Option<RenderTextureFiltering> {
    match id {
      ViewId::Own(_) => self.options.asset.object.map(|object| object.texture_filtering),
      ViewId::Capture(_) => self.get_capture()?.get_texture_filtering(),
    }
  }

  /// Iterates over the texture filterings its views set for themselves.
  pub(crate) fn list_texture_filterings(&self) -> impl Iterator<Item = RenderTextureFiltering> {
    [ViewId::Own(self.id), ViewId::Capture(self.id)]
      .into_iter()
      .filter_map(|id| self.get_texture_filtering(id))
  }

  pub(crate) fn get_view_mut(&mut self, id: ViewId) -> Option<&mut SceneView> {
    match id {
      ViewId::Own(_) => self.get_shown_view_mut(),
      ViewId::Capture(_) => self.get_capture_mut()?.get_scene_view_mut(),
    }
  }

  /// Shows `scene` through `view`, which takes over the resources of the view before it, with the overlays waiting for
  /// the scene.
  pub(crate) fn show(&mut self, scene: RenderSceneId, mut view: Box<SceneView>) {
    self.leave_shown(Some(scene));

    let last: Option<Box<SceneView>> = self
      .shown
      .take()
      .map(|shown| shown.view)
      .or(self.resting.take().map(|resting| resting.view));

    if let Some(last) = last {
      view.reuse_resources(*last);
    }

    self.shown = Some(ShownView { scene, view });
    self.overlays.show(scene);
  }

  /// Stops showing any scene from `now` on, and keeps the resources of its view for the next one in `view`, a new view
  /// that refers to nothing of the scene.
  pub(crate) fn rest(&mut self, mut view: Box<SceneView>, now: Instant) {
    self.leave_shown(None);

    if let Some(shown) = self.shown.take() {
      view.reuse_resources(*shown.view);
      self.resting = Some(RestingView { view, since: now });
    }
  }

  /// Returns whether it keeps a view for the next scene.
  pub(crate) fn is_resting(&self) -> bool {
    self.resting.is_some()
  }

  /// Frees the view kept for the next scene once it rested for `REST_MOST`, or at once when memory `is_short`.
  pub(crate) fn sweep_resting(&mut self, now: Instant, is_short: bool) {
    self
      .resting
      .take_if(|resting| is_short || now.duration_since(resting.since) >= Self::REST_MOST);
  }

  /// Stops showing any scene and frees every view, whose GPU is going.
  pub(crate) fn release_views(&mut self) {
    self.leave_shown(None);
    self.shown = None;
    self.resting = None;
  }

  /// Ends work tied to the view it showed: all picks reply with nothing and the sequence stops, as does a capture
  /// unless its scene is `next`.
  fn leave_shown(&mut self, next: Option<RenderSceneId>) {
    if self
      .get_capture()
      .is_some_and(|capture| next != Some(capture.get_scene()))
    {
      self.stop_capture("The viewport shows another scene than the capture was asked of");
    }

    self.stop_sequence("The viewport shows another scene than the sequence was asked of");

    for entry in std::mem::take(&mut self.picks_in_flight) {
      entry.pick.miss(entry.frame);
    }

    self.answer_picks_unseen();
  }

  /// Returns the visible rectangle in a window frame of the given size, or `None` when none of it is visible.
  pub(crate) fn get_drawn_rect(&self, width: u32, height: u32) -> Option<RenderRect> {
    self.layout.as_ref().and_then(|layout| layout.rect.clip(width, height))
  }

  /// Returns the device pixels per CSS pixel.
  pub(crate) fn get_scale(&self) -> f32 {
    self.layout.as_ref().map_or(1.0, |layout| layout.scale.max(0.1))
  }

  /// Returns the viewport's height in CSS pixels, in which drags are measured.
  pub(crate) fn get_css_height(&self) -> f32 {
    self
      .layout
      .as_ref()
      .map_or(1.0, |layout| layout.rect.height as f32 / layout.scale.max(0.1))
  }
}
