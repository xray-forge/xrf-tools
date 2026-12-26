use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use xrf_collections::BTreeMap;
use xrf_editor_core::TauriResult;
use xrf_error::{XrfError, XrfResult};
use xrf_icon_renderer::IconRenderer;
use xrf_renderer::{CaptureEvent, EmbeddedShaders, RecordEvent, RenderCommand, RenderQueue, RenderWait, SequenceEvent};
use xrf_renderer_contract::{
  RenderCaptureCopy, RenderDeviceReport, RenderEventSink, RenderFrameReport, RenderLevelHit, RenderLibraries,
  RenderLoadReport, RenderMapCapture, RenderMemoryDetail, RenderMemoryReport, RenderObjectCapture, RenderOverlay,
  RenderPick, RenderRetainId, RenderSceneId, RenderScreenshot, RenderSelection, RenderSequenceCapture, RenderSettings,
  RenderTextureReport, RenderViewOptions, RenderViewportId, RenderViewportLayout, RenderWindowHost,
};
use xrf_renderer_host::ShaderOverrides;
use xrf_vfs::XraySearch;

use crate::renderer::{RenderAnswer, RenderPickRequest};
use crate::world::WorldState;

/// Handle to the renderer that sends each call as a command to the render thread's queue.
///
/// A query about a viewport waits up to `RenderAnswer::TIMEOUT`. A clone addresses the same renderer.
#[derive(Clone)]
pub struct Renderer {
  queue: RenderQueue,
  /// Number of the last attached viewport, 0 before the first.
  last_id: Arc<AtomicU32>,
  /// Number of the last retain, 0 before the first.
  last_retain: Arc<AtomicU32>,
  /// Lock that lets the icon renderers from `attach_icons` draw one icon at a time.
  icon_turn: Arc<Mutex<()>>,
}

impl Renderer {
  /// Creates a renderer over the render thread fed by `queue`, with no viewport attached.
  pub fn new(queue: RenderQueue) -> Self {
    Self {
      queue,
      last_id: Arc::new(AtomicU32::new(0)),
      last_retain: Arc::new(AtomicU32::new(0)),
      icon_turn: Arc::default(),
    }
  }

  /// Starts the GPU and keeps it running until the returned retain is released.
  ///
  /// Returns `None` once the retain numbers run out. `RenderViewports` retains on behalf of a window.
  pub(crate) fn retain(&self) -> Option<RenderRetainId> {
    let last: u32 = self
      .last_retain
      .try_update(Ordering::Relaxed, Ordering::Relaxed, |last| last.checked_add(1))
      .ok()?;
    let id: RenderRetainId = RenderRetainId(last + 1);

    self.queue.send(RenderCommand::Retain { id });

    Some(id)
  }

  /// Releases a retain; the GPU stops a few seconds after the last retain and viewport are gone.
  pub(crate) fn release_retain(&self, id: RenderRetainId) {
    self.queue.send(RenderCommand::Release { id });
  }

  /// Starts drawing a viewport into a window and returns its number, or `None` once the viewport numbers run out.
  ///
  /// A number is never reused. `RenderViewports` attaches the world alongside.
  pub(crate) fn attach_viewport(
    &self,
    host: Arc<dyn RenderWindowHost>,
    sink: Box<dyn RenderEventSink>,
  ) -> Option<RenderViewportId> {
    let id: RenderViewportId = self.number_viewport()?;

    self.queue.send(RenderCommand::Attach { id, host, sink });

    Some(id)
  }

  /// Attaches a viewport without a window that draws icons in `world`, using the shader overrides of `search`.
  ///
  /// The viewport is detached when the returned renderer is dropped. Icon renderers open at the same time take turns,
  /// one icon each. Drawing blocks until each icon is done, so call it off the application's pool
  /// (`ExecutionState::run_waiting`).
  ///
  /// # Errors
  ///
  /// Returns an error once the viewport numbers run out.
  pub fn attach_icons(&self, world: &WorldState, search: &XraySearch) -> XrfResult<IconRenderer> {
    let viewport: RenderViewportId = self
      .number_viewport()
      .ok_or_else(|| XrfError::internal("No viewport number is left to draw icons in"))?;

    log::debug!("Attached viewport {viewport} to draw icons");
    self.override_shaders(search);

    Ok(IconRenderer::attach(self.get_queue(), world.share(), viewport).with_turn(Arc::clone(&self.icon_turn)))
  }

  /// Stops drawing a viewport and releases its swapchain on the render thread.
  ///
  /// `RenderViewports` detaches the world and the viewport's shows alongside.
  pub(crate) fn detach_viewport(&self, id: RenderViewportId) {
    self.queue.send(RenderCommand::Detach { id });
  }

  /// Waits up to `wait` for the render thread to handle every command sent before.
  pub(crate) fn wait_handled(&self, wait: Duration) -> RenderWait {
    self.queue.wait_handled(wait)
  }

  /// Detaches every viewport and stops the render thread, waiting up to `wait` for the GPU to be released.
  pub fn stop(&self, wait: Duration) -> RenderWait {
    self.queue.stop(wait)
  }

  /// Sets a viewport's position and size within its window.
  pub fn set_viewport_layout(&self, id: RenderViewportId, layout: RenderViewportLayout) {
    self.queue.send(RenderCommand::Layout { id, layout });
  }

  /// Returns what a viewport's level draws under the point of `request`, after the viewport's next frame.
  ///
  /// A viewport that is not drawn or shows nothing returns no hit at once.
  ///
  /// # Errors
  ///
  /// Returns an error when no answer comes in time or the pick fails.
  pub async fn pick(&self, id: RenderViewportId, request: RenderPickRequest) -> TauriResult<Option<RenderLevelHit>> {
    let RenderPickRequest { x, y, is_through } = request;
    let answer: Receiver<XrfResult<RenderPick>> = self.ask(|reply| RenderCommand::Pick {
      id,
      x,
      y,
      is_through,
      reply,
    });

    RenderAnswer::await_viewport(answer, id, "pick")
      .await?
      .map(|pick| pick.hit)
      .map_err(|error| error.to_string())
  }

  /// Returns the load result of every texture a viewport's level samples.
  ///
  /// # Errors
  ///
  /// Returns an error when no answer comes in time.
  pub async fn describe_texture_loads(&self, id: RenderViewportId) -> TauriResult<Vec<RenderTextureReport>> {
    let answer: Receiver<Vec<RenderTextureReport>> = self.ask(|reply| RenderCommand::DescribeTextures { id, reply });

    RenderAnswer::await_viewport(answer, id, "texture loads").await
  }

  /// Returns the load progress of the level a viewport was last asked to show.
  ///
  /// The viewport's `Load` events report the drawn level instead, which is the previous one while another loads.
  /// Returns `None` before the requested level's view is made, or when the viewport shows no level.
  ///
  /// # Errors
  ///
  /// Returns an error when no answer comes in time.
  pub async fn describe_load(&self, id: RenderViewportId) -> TauriResult<Option<RenderLoadReport>> {
    let answer: Receiver<Option<RenderLoadReport>> = self.ask(|reply| RenderCommand::DescribeLoad { id, reply });

    RenderAnswer::await_viewport(answer, id, "load").await
  }

  /// Returns the frame costs a viewport last reported in a `Frame` event, or `None` before its first report.
  ///
  /// # Errors
  ///
  /// Returns an error when no answer comes in time.
  pub async fn describe_frame(&self, id: RenderViewportId) -> TauriResult<Option<RenderFrameReport>> {
    let answer: Receiver<Option<RenderFrameReport>> = self.ask(|reply| RenderCommand::DescribeFrame { id, reply });

    RenderAnswer::await_viewport(answer, id, "frame").await
  }

  /// Requests the renderer's GPU memory and the process's share of the GPU's own memory, read to `detail`.
  ///
  /// The reply is dropped while no render thread runs, and is `None` while the thread runs without a GPU.
  pub fn describe_memory(&self, detail: RenderMemoryDetail) -> Receiver<Option<RenderMemoryReport>> {
    self.ask(|reply| RenderCommand::DescribeMemory { detail, reply })
  }

  /// Returns the graphics libraries shipped with the renderer.
  pub fn describe_libraries(&self) -> RenderLibraries {
    self.queue.describe_libraries()
  }

  /// Returns the GPU every viewport is drawn on and its capabilities, or `None` while no GPU is started.
  pub fn describe_device(&self) -> Option<RenderDeviceReport> {
    self.queue.describe_device()
  }

  /// Returns a spawned object's bounding sphere in renderer space: centre, then radius.
  ///
  /// Returns `None` until the object's model is in the scene.
  ///
  /// # Errors
  ///
  /// Returns an error when no answer comes in time.
  pub async fn locate_spawn_object(&self, id: RenderViewportId, object: u32) -> TauriResult<Option<[f32; 4]>> {
    let answer: Receiver<Option<[f32; 4]>> = self.ask(|reply| RenderCommand::LocateSpawnObject { id, object, reply });

    RenderAnswer::await_viewport(answer, id, "location").await
  }

  /// Requests a copy of a viewport's next presented frame; the reply is dropped for a viewport that is not drawn.
  pub fn capture_viewport(&self, id: RenderViewportId) -> Receiver<XrfResult<RenderCaptureCopy>> {
    self.ask(|reply| RenderCommand::Capture { id, reply })
  }

  /// Requests a copy of a viewport's next finished frame, drawn as `screenshot` describes.
  ///
  /// The reply is dropped for a viewport that is not drawn.
  pub fn screenshot_viewport(
    &self,
    id: RenderViewportId,
    screenshot: RenderScreenshot,
  ) -> Receiver<XrfResult<RenderCaptureCopy>> {
    self.ask(|reply| RenderCommand::Screenshot { id, screenshot, reply })
  }

  /// Captures a level map in a viewport, sending its progress and result; dropping the receiver stops the capture.
  pub fn capture_map(&self, id: RenderViewportId, capture: RenderMapCapture) -> Receiver<CaptureEvent> {
    self.ask(|events| RenderCommand::CaptureMap { id, capture, events })
  }

  /// Captures the single object of a viewport's scene, sending its progress and result; dropping the receiver stops it.
  pub fn capture_object(&self, id: RenderViewportId, capture: RenderObjectCapture) -> Receiver<CaptureEvent> {
    self.ask(|events| RenderCommand::CaptureObject { id, capture, events })
  }

  /// Draws a sequence of frames through a viewport's own view, sending each one; dropping the receiver stops it.
  pub fn capture_sequence(&self, id: RenderViewportId, sequence: RenderSequenceCapture) -> Receiver<SequenceEvent> {
    self.ask(|events| RenderCommand::CaptureSequence { id, sequence, events })
  }

  /// Records a viewport's presented frames at `size`, at most 60 per second, sending each one.
  ///
  /// A frame due while the receiver holds every buffer is dropped and counted. Dropping the receiver stops the
  /// recording.
  pub fn record(&self, id: RenderViewportId, size: (u32, u32)) -> Receiver<RecordEvent> {
    self.ask(|events| RenderCommand::Record { id, size, events })
  }

  /// Stops a viewport's recording at once, even when the viewport draws no frames.
  pub fn stop_record(&self, id: RenderViewportId) {
    self.queue.send(RenderCommand::StopRecord { id });
  }

  /// Advances every scene's clock by `step` per frame from the next frame on, or by real time for `None`.
  pub fn step_clock(&self, step: Option<Duration>) {
    self.queue.send(RenderCommand::StepClock { step });
  }

  /// Sets a viewport's view options: its mode, passes and overlays.
  pub fn set_view_options(&self, id: RenderViewportId, options: RenderViewOptions) {
    self.queue.send(RenderCommand::Options {
      id,
      options: Box::new(options),
    });
  }

  /// Replaces the overlays drawn over a viewport's frame, at once or from the first frame that shows `scene`.
  pub fn set_overlays(&self, id: RenderViewportId, overlays: Vec<RenderOverlay>, scene: Option<u32>) {
    self.queue.send(RenderCommand::Overlays {
      id,
      overlays,
      scene: scene.map(RenderSceneId),
    });
  }

  /// Marks the selected part of a viewport's level; `None` clears the selection.
  pub fn set_selection(&self, id: RenderViewportId, selection: Option<RenderSelection>) {
    self.queue.send(RenderCommand::Selection { id, selection });
  }

  /// Reloads every drawn texture with one of these names: lowercase, without directory or extension.
  pub fn reload_textures(&self, names: Vec<String>) {
    if !names.is_empty() {
      self.queue.send(RenderCommand::ReloadTextures { names });
    }
  }

  /// Replaces the embedded shaders of every viewport with the sources under `shaders\xrf` in the tree of `search`.
  ///
  /// The overrides of the tree shown before are dropped. Overrides that cannot be read are logged, and the embedded
  /// shaders draw instead.
  pub fn override_shaders(&self, search: &XraySearch) {
    let modules: BTreeMap<String, String> = ShaderOverrides::read(search, EmbeddedShaders::list_names())
      .unwrap_or_else(|error| {
        log::warn!("The shader overrides did not read, so the embedded shaders draw: {error}");
        BTreeMap::new()
      });

    self.queue.send(RenderCommand::ShaderOverrides { modules });
  }

  /// Returns the render thread's queue.
  pub(crate) fn get_queue(&self) -> RenderQueue {
    self.queue.clone()
  }

  /// Applies settings to every viewport, now and in every render thread started later.
  pub fn configure(&self, settings: RenderSettings) {
    self.queue.send(RenderCommand::Settings { settings });
  }

  /// Returns the next viewport number, or `None` once the numbers run out.
  fn number_viewport(&self) -> Option<RenderViewportId> {
    self
      .last_id
      .try_update(Ordering::Relaxed, Ordering::Relaxed, |last| last.checked_add(1))
      .ok()
      .map(|last| RenderViewportId(last + 1))
  }

  /// Sends the command `ask` builds around a reply channel, and returns the receiving end.
  fn ask<T>(&self, ask: impl FnOnce(Sender<T>) -> RenderCommand) -> Receiver<T> {
    let (reply, answer) = channel();

    self.queue.send(ask(reply));

    answer
  }
}
