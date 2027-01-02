use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use xrf_error::{XrfError, XrfResult};
use xrf_image::RgbaImage;
use xrf_job::JobHandle;
use xrf_level_presentation::LevelRenderSource;
use xrf_renderer::{CaptureEvent, RenderCommand, RenderQueue};
use xrf_renderer_contract::{RenderMapCapture, RenderViewOptions, RenderViewportId};
use xrf_renderer_host::OffscreenWindowHost;
use xrf_world::{World, WorldLevelFindings, WorldSceneSource, WorldWeatherPlay, WorldWeatherTransition};

use crate::level::LevelMapSource;
use crate::picture::LevelMapTiles;
use crate::renderer::{LevelMapDrawing, LevelMapLook, LevelMapRendererSink};
use crate::request::LevelMapRequest;

/// Draws level maps one at a time through a running renderer, in a hidden viewport of its own that is detached on drop.
pub struct LevelMapRenderer {
  queue: RenderQueue,
  world: Arc<Mutex<World>>,
  viewport: RenderViewportId,
  sink: LevelMapRendererSink,
  look: LevelMapLook,
}

impl LevelMapRenderer {
  /// Longest wait for the weather, and then without progress, before a map is given up. The first map waits for its
  /// level to load and for every pipeline to compile, which takes tens of seconds on a driver without a cache.
  const STALL: Duration = Duration::from_secs(180);

  /// Interval at which the wait for the weather looks again.
  const POLL: Duration = Duration::from_millis(20);

  /// Attaches `viewport`, an id the host uses nowhere else, to the renderer behind `queue` and the `world` it draws.
  pub fn attach(queue: RenderQueue, world: Arc<Mutex<World>>, viewport: RenderViewportId) -> Self {
    let sink: LevelMapRendererSink = LevelMapRendererSink::default();

    // A window size of zero, so only captures are drawn.
    queue.send(RenderCommand::Attach {
      id: viewport,
      host: Arc::new(OffscreenWindowHost::new(0, 0)),
      sink: Box::new(sink.clone()),
    });

    Self {
      queue,
      world,
      viewport,
      sink,
      look: LevelMapLook::default(),
    }
  }

  /// Sets what the maps show and the weather that lights them.
  #[must_use]
  pub fn with_look(mut self, look: LevelMapLook) -> Self {
    self.look = look;

    self
  }

  /// Draws the map of `source` that `request` describes, reports its tiles to `job`, and removes the level from the
  /// GPU.
  ///
  /// Returns `None` when `job` was cancelled.
  ///
  /// # Errors
  ///
  /// Returns an error when the request describes no map, the game has no such weather, its weathers or console defaults
  /// cannot be read, or the renderer runs another capture, sequence or recording, and an internal error when it cannot
  /// draw.
  pub fn render(
    &mut self,
    job: &JobHandle,
    source: &LevelMapSource,
    request: LevelMapRequest,
  ) -> XrfResult<Option<LevelMapDrawing>> {
    let capture: RenderMapCapture = request.to_capture()?;
    let weather: Option<String> = source.choose_weather(self.look.weather.as_deref())?;
    let options: RenderViewOptions = self.look.to_view_options(source.read_console_defaults()?);
    let shown: LevelRenderSource = source.create_render_source();
    let scene: Option<String> = shown.get_scene_key();

    self.show(shown, options, weather.as_deref());

    let map: XrfResult<Option<RgbaImage>> = self.draw(job, &capture, weather.is_some());
    let findings: WorldLevelFindings = self.release(scene.as_deref());

    Ok(map?.map(|map| LevelMapDrawing { map, weather, findings }))
  }

  /// Shows the level under the look's `weather`, with its clock held at the look's time.
  fn show(&self, source: LevelRenderSource, options: RenderViewOptions, weather: Option<&str>) {
    self.queue.send(RenderCommand::Options {
      id: self.viewport,
      options: Box::new(options),
    });
    self.sink.forget_weather();

    let mut world: MutexGuard<'_, World> = self.lock_world();

    // Attached anew for every level, so nothing of the last one's weather is left. A new clock is paused.
    world.attach(self.viewport, Box::new(self.sink.clone()));
    world.set_toggles(self.viewport, self.look.to_world_toggles());
    world.seek_weather(self.viewport, self.look.time);
    world.play_weather(
      self.viewport,
      weather.map_or(WorldWeatherPlay::None, |name| WorldWeatherPlay::Cycle {
        name: name.to_owned(),
      }),
      WorldWeatherTransition::Cut,
    );
    world.show_level(self.viewport, Some(Arc::new(source)));
  }

  /// Captures the shown level once its weather plays, if it has one. The capture itself waits for the level.
  fn draw(&self, job: &JobHandle, capture: &RenderMapCapture, is_weathered: bool) -> XrfResult<Option<RgbaImage>> {
    if is_weathered && !self.await_weather(job)? {
      return Ok(None);
    }

    let (events, heard): (_, Receiver<CaptureEvent>) = channel();

    self.queue.send(RenderCommand::CaptureMap {
      id: self.viewport,
      capture: *capture,
      events,
    });

    LevelMapTiles {
      capture,
      stall: Self::STALL,
      find_failure: &|| self.sink.get_failure(),
    }
    .receive(job, &heard)
  }

  /// Waits until the weather plays, and returns whether it does: false when `job` was cancelled.
  fn await_weather(&self, job: &JobHandle) -> XrfResult<bool> {
    let started: Instant = Instant::now();

    while !self.sink.is_weather_playing() {
      if job.is_cancelled() {
        return Ok(false);
      }

      if let Some(failure) = self.sink.get_failure() {
        return Err(XrfError::internal(format!("The renderer draws nothing: {failure}")));
      }

      if started.elapsed() >= Self::STALL {
        return Err(XrfError::internal(format!(
          "The level's weather did not play for {} seconds",
          Self::STALL.as_secs()
        )));
      }

      thread::sleep(Self::POLL);
    }

    Ok(true)
  }

  /// Removes the shown level, the only one of its `scene` key, and returns what of it could not be drawn.
  fn release(&self, scene: Option<&str>) -> WorldLevelFindings {
    let mut world: MutexGuard<'_, World> = self.lock_world();
    let findings: WorldLevelFindings = world.describe_findings(self.viewport);

    world.detach(self.viewport);

    if let Some(scene) = scene {
      world.forget_scene(scene);
    }

    findings
  }

  fn lock_world(&self) -> MutexGuard<'_, World> {
    self.world.lock().unwrap_or_else(PoisonError::into_inner)
  }
}

impl Drop for LevelMapRenderer {
  fn drop(&mut self) {
    self.queue.send(RenderCommand::Detach { id: self.viewport });
  }
}
