use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::time::Duration;

use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_renderer_contract::{
  RenderCaptureCopy, RenderEventSink, RenderFrameReport, RenderLoadReport, RenderMapCapture, RenderMemoryDetail,
  RenderMemoryReport, RenderObjectCapture, RenderOverlay, RenderPick, RenderRetainId, RenderSceneId, RenderScreenshot,
  RenderSelection, RenderSequenceCapture, RenderSettings, RenderTextureReport, RenderUiOverlay,
  RenderUiOverlayTextures, RenderViewOptions, RenderViewportId, RenderViewportLayout, RenderWindowHost,
};

use crate::capture::capture_event::CaptureEvent;
use crate::capture::record::record_event::RecordEvent;
use crate::capture::sequence::sequence_event::SequenceEvent;

/// Command for the render thread, sent through a [`crate::RenderQueue`]; only that thread touches the GPU.
pub enum RenderCommand {
  /// Draws a viewport into the window of `host`. Until it is laid out there, only its captures are drawn.
  Attach {
    id: RenderViewportId,
    host: Arc<dyn RenderWindowHost>,
    sink: Box<dyn RenderEventSink>,
  },
  Detach {
    id: RenderViewportId,
  },
  /// Starts the GPU if needed and keeps it until released, so a tool whose viewports come and go never waits for it.
  Retain {
    id: RenderRetainId,
  },
  /// Releases a retain; the GPU stops a few seconds after the last retain and viewport are gone.
  Release {
    id: RenderRetainId,
  },
  Layout {
    id: RenderViewportId,
    layout: RenderViewportLayout,
  },
  Settings {
    settings: RenderSettings,
  },
  /// Sets whether the application is in the background, which applies the frame rate's background limit
  /// (`RenderFrameRate::get_applied`); kept for threads started later.
  Background {
    is_background: bool,
  },
  /// Sets whether viewports of hidden windows are still drawn, so that their views settle and can be captured; kept for
  /// threads started later.
  ///
  /// They are drawn into an offscreen image of the window's size, at the background limit while no drawn window is
  /// visible.
  DrawHidden {
    is_drawn: bool,
  },
  Options {
    id: RenderViewportId,
    options: Box<RenderViewOptions>,
  },
  /// Replaces a viewport's overlays, at once or from the first frame that shows `scene`.
  Overlays {
    id: RenderViewportId,
    overlays: Vec<RenderOverlay>,
    scene: Option<RenderSceneId>,
  },
  /// Replaces the UI overlay drawn over a viewport's window, above all viewports and overlays.
  UiOverlay {
    id: RenderViewportId,
    ui_overlay: RenderUiOverlay,
  },
  /// Changes the textures of a viewport's UI overlay; every change is applied, in order.
  UiOverlayTextures {
    id: RenderViewportId,
    textures: RenderUiOverlayTextures,
  },
  /// Marks the selected part of a viewport's level, or clears the selection with `None`.
  Selection {
    id: RenderViewportId,
    selection: Option<RenderSelection>,
  },
  /// Identifies what a viewport draws at a point, in CSS pixels from its corner, and replies after its next frame.
  ///
  /// No reply comes for a viewport that is not drawn. `is_through` ignores glass and other translucent surfaces and
  /// returns what is behind them.
  Pick {
    id: RenderViewportId,
    x: f32,
    y: f32,
    is_through: bool,
    reply: Sender<XrfResult<RenderPick>>,
  },
  /// Replies with the state of every texture a viewport's level samples, or nothing when it draws no level.
  DescribeTextures {
    id: RenderViewportId,
    reply: Sender<Vec<RenderTextureReport>>,
  },
  /// Replies with the load progress of the level a viewport was last asked to show, or `None` before it is created.
  DescribeLoad {
    id: RenderViewportId,
    reply: Sender<Option<RenderLoadReport>>,
  },
  /// Replies with a scene's load progress, shown or not, or `None` when the scene does not exist or no GPU runs.
  DescribeSceneLoad {
    id: RenderSceneId,
    reply: Sender<Option<RenderLoadReport>>,
  },
  /// Replies with a viewport's last frame cost report, or `None` before its first one.
  DescribeFrame {
    id: RenderViewportId,
    reply: Sender<Option<RenderFrameReport>>,
  },
  /// Replies with the renderer's GPU memory and the process's use of the GPU's own memory, at the given `detail`, or
  /// `None` without a GPU.
  DescribeMemory {
    detail: RenderMemoryDetail,
    reply: Sender<Option<RenderMemoryReport>>,
  },
  /// Replies with the bounding sphere of a spawned object in a viewport's level, or `None` until its model is in the
  /// scene.
  LocateSpawnObject {
    id: RenderViewportId,
    object: u32,
    reply: Sender<Option<[f32; 4]>>,
  },
  /// Reloads the textures with these file names (lowercase, without directory or extension) in every scene and weather,
  /// after their files changed.
  ReloadTextures {
    names: Vec<String>,
  },
  /// Replaces the embedded shader modules of the same names (`EmbeddedShaders`) with these sources, discarding earlier
  /// overrides; an empty map restores the embedded modules.
  ///
  /// Unknown names are ignored with a warning, and a module whose override fails falls back to its embedded source with
  /// a warning.
  ShaderOverrides {
    modules: BTreeMap<String, String>,
  },
  /// Captures a viewport's next presented frame; no reply comes for a viewport that is not drawn.
  Capture {
    id: RenderViewportId,
    reply: Sender<XrfResult<RenderCaptureCopy>>,
  },
  /// Captures a viewport's next finished frame whole, whatever part its window shows, drawn as `screenshot` asks; no
  /// reply comes for a viewport that is not drawn.
  Screenshot {
    id: RenderViewportId,
    screenshot: RenderScreenshot,
    reply: Sender<XrfResult<RenderCaptureCopy>>,
  },
  /// Captures a level map in a viewport beside its own frames, sending `events` each tile as it is read back.
  ///
  /// Dropping the receiver stops the capture at its next event.
  CaptureMap {
    id: RenderViewportId,
    capture: RenderMapCapture,
    events: Sender<CaptureEvent>,
  },
  /// Takes a picture of the object in a viewport's scene, with the picture's own look, as `CaptureMap` captures a map.
  ///
  /// `events` receives one shot, which `ObjectPicture::reduce` turns into the picture.
  CaptureObject {
    id: RenderViewportId,
    capture: RenderObjectCapture,
    events: Sender<CaptureEvent>,
  },
  /// Draws a sequence of frames in a viewport through its own view, sending `events` each frame as it is read back.
  ///
  /// Only one sequence runs at a time over all viewports, since it sets the clock of every scene. Dropping the receiver
  /// stops it at its next event.
  CaptureSequence {
    id: RenderViewportId,
    sequence: RenderSequenceCapture,
    events: Sender<SequenceEvent>,
  },
  /// Records a viewport's presented frames at up to 60 a second, scaled to `size` pixels, sending each to `events`.
  ///
  /// Dropping the receiver stops it at its next frame.
  Record {
    id: RenderViewportId,
    size: (u32, u32),
    events: Sender<RecordEvent>,
  },
  /// Stops a viewport's recording at once.
  ///
  /// An idle viewport sends no frames, so a dropped receiver would go unnoticed and block every other long job.
  StopRecord {
    id: RenderViewportId,
  },
  /// Advances every scene's clock by a fixed `step` per frame from the next frame on; `None` follows real time.
  StepClock {
    step: Option<Duration>,
  },
  /// Replies once every command sent before it is handled.
  Handled {
    reply: Sender<()>,
  },
  /// Loses the GPU's device on purpose, to check that the renderer starts again as after a driver reset.
  LoseGpu,
  /// Detaches all viewports and stops the thread at once, replying when the GPU is released.
  ///
  /// An attach sent after it keeps the thread running, and then no reply comes.
  Stop {
    reply: Sender<()>,
  },
}
