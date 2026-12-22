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

/// What the render thread is told, through a [`crate::RenderQueue`]; it is the only one touching the GPU.
pub enum RenderCommand {
  /// Draws a viewport into the window of `host`. Until it is laid out somewhere in it, its captures alone are drawn.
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
  /// Releases a retain; the GPU stops a few seconds after the last retain and viewport.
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
  /// Says whether the application is in the background, where frames are paced by the frame rate's background limit
  /// (`RenderFrameRate::get_applied`); kept for threads started later, as settings are.
  Background {
    is_background: bool,
  },
  /// Says whether a hidden window's viewports are still drawn: drawn into an image of the window's size in place of its
  /// swapchain's, as an offscreen window always is, paced by the background limit while no window drawn shows, so their
  /// views settle and are captured as if it showed. Kept for threads started later, as settings are.
  DrawHidden {
    is_drawn: bool,
  },
  Options {
    id: RenderViewportId,
    options: Box<RenderViewOptions>,
  },
  /// Replaces a viewport's overlays, at once or from the first frame it shows `scene`.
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
  /// Changes a viewport UI overlay's textures, applied in order without skipping.
  UiOverlayTextures {
    id: RenderViewportId,
    textures: RenderUiOverlayTextures,
  },
  /// Marks what of a viewport's level is selected, or nothing for `None`.
  Selection {
    id: RenderViewportId,
    selection: Option<RenderSelection>,
  },
  /// Names what a viewport draws under one of its points, CSS pixels from its corner, answered after its next frame;
  /// the answer never comes for a viewport the renderer does not draw. `is_through` passes glass and every other
  /// translucent surface by, naming what stands behind it.
  Pick {
    id: RenderViewportId,
    x: f32,
    y: f32,
    is_through: bool,
    reply: Sender<XrfResult<RenderPick>>,
  },
  /// Says what became of every texture a viewport's level samples; empty where it draws no level.
  DescribeTextures {
    id: RenderViewportId,
    reply: Sender<Vec<RenderTextureReport>>,
  },
  /// Says how far the level a viewport was last asked to show has loaded; none before its view is made.
  DescribeLoad {
    id: RenderViewportId,
    reply: Sender<Option<RenderLoadReport>>,
  },
  /// Says how far a scene's level has loaded, shown by a viewport or kept by none; none for a scene not made yet, gone,
  /// or while no GPU runs.
  DescribeSceneLoad {
    id: RenderSceneId,
    reply: Sender<Option<RenderLoadReport>>,
  },
  /// Says what a viewport's frames cost when it last reported them; none before its first report.
  DescribeFrame {
    id: RenderViewportId,
    reply: Sender<Option<RenderFrameReport>>,
  },
  /// Says what the renderer holds on the GPU and what the GPU's own memory holds of the process, read to `detail`;
  /// none without a GPU.
  DescribeMemory {
    detail: RenderMemoryDetail,
    reply: Sender<Option<RenderMemoryReport>>,
  },
  /// Finds a spawned object's bounding sphere in a viewport's level, none until its model is in the scene.
  LocateSpawnObject {
    id: RenderViewportId,
    object: u32,
    reply: Sender<Option<[f32; 4]>>,
  },
  /// Loads again every texture of these file names (lowercase, without directory or extension), in every scene and
  /// weather: their files changed.
  ReloadTextures {
    names: Vec<String>,
  },
  /// Draws with these sources in place of the embedded modules of the same names (`EmbeddedShaders`), replacing the
  /// overrides sent before; empty draws with the embedded modules alone. A name the renderer has no module of is warned
  /// of and left out, and a module whose overrides fail draws from its embedded source with a warning.
  ShaderOverrides {
    modules: BTreeMap<String, String>,
  },
  /// Reads a viewport's next presented frame back; the answer never comes for a viewport the renderer does not draw.
  Capture {
    id: RenderViewportId,
    reply: Sender<XrfResult<RenderCaptureCopy>>,
  },
  /// Reads a viewport's next finished frame back whole, drawn as `screenshot` asks, whatever of it the window shows;
  /// the answer never comes for a viewport the renderer does not draw.
  Screenshot {
    id: RenderViewportId,
    screenshot: RenderScreenshot,
    reply: Sender<XrfResult<RenderCaptureCopy>>,
  },
  /// Captures a level map in a viewport, beside its own frames until it ends, telling `events` of each tile as it
  /// comes back; one capture at a time a viewport. Dropping the receiving end stops it, at its next word.
  CaptureMap {
    id: RenderViewportId,
    capture: RenderMapCapture,
    events: Sender<CaptureEvent>,
  },
  /// Takes a picture of the object a viewport's scene holds as `CaptureMap` captures a map, in the picture's own look
  /// whatever the viewport's, telling `events` of its one shot, which `ObjectPicture::reduce` makes the picture of.
  CaptureObject {
    id: RenderViewportId,
    capture: RenderObjectCapture,
    events: Sender<CaptureEvent>,
  },
  /// Draws a sequence of frames in a viewport through its own view, telling `events` of each frame as it comes back;
  /// one sequence at a time over every viewport, as it paces the clock every scene moves by. Dropping the receiving end
  /// stops it, at its next word.
  CaptureSequence {
    id: RenderViewportId,
    sequence: RenderSequenceCapture,
    events: Sender<SequenceEvent>,
  },
  /// Records a viewport's presented frames at up to 60 a second, scaled to `size` pixels, sending each to `events`.
  /// Dropping the receiver stops it at its next frame.
  Record {
    id: RenderViewportId,
    size: (u32, u32),
    events: Sender<RecordEvent>,
  },
  /// Stops a viewport's recording at once; an idle viewport sends no frame whose failed send would end it, and would
  /// otherwise block every other long job.
  StopRecord {
    id: RenderViewportId,
  },
  /// Draws every scene's frames `step` apart on its clock from the next on, however long each takes; none at the time
  /// each is drawn.
  StepClock {
    step: Option<Duration>,
  },
  /// Answers once every command sent before it is handled.
  Handled {
    reply: Sender<()>,
  },
  /// Loses the GPU, as a driver's reset does.
  #[cfg(test)]
  LoseGpu,
  /// Detaches every viewport and stops the thread at once, answering once the GPU is let go; an attach sent after it
  /// keeps the thread running and lets the answer go unsent.
  Stop {
    reply: Sender<()>,
  },
}
