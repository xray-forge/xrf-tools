use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use xrf_renderer_contract::RenderLighting;
use xrf_streaming::{LoadNode, LoadPriority, LoadWorkers};

use crate::contract::weather::world_ambient_report::WorldAmbientReport;
use crate::contract::weather::world_weather_control::WorldWeatherControl;
use crate::contract::weather::world_weather_play::WorldWeatherPlay;
use crate::contract::weather::world_weather_report::WorldWeatherReport;
use crate::contract::weather::world_weather_transition::WorldWeatherTransition;
use crate::host::world_host_clock::WorldHostClock;
use crate::host::world_level_read::WorldLevelRead;
use crate::host::world_level_source::WorldLevelSource;
use crate::host::world_level_weather::WorldLevelWeather;
use crate::weather::played_weather::PlayedWeather;
use crate::weather::thunder::thunder_play::ThunderPlay;
use crate::weather::weather_lighting::WeatherLighting;
use crate::weather::weather_load::WeatherLoad;
use crate::weather::weather_player::WeatherPlayer;
use crate::weather::weather_request::WeatherRequest;

/// Shortest time between two reports of a running clock.
const REPORT_INTERVAL: Duration = Duration::from_millis(100);

/// Weather of one viewport: the requested play over the level's weather data, and the resulting lighting.
///
/// Cycles are read through the level's source on the loader threads. A request outlives the level it was made for, so
/// one made before a level is shown plays once it is.
pub(crate) struct ViewportWeather {
  player: WeatherPlayer,
  request: WeatherRequest,
  source: Option<Arc<dyn WorldLevelSource>>,
  /// Weather data of the shown level, once read.
  level: Option<Arc<WorldLevelWeather>>,
  /// Counter raised by each level shown and each request, so a late read for an older one is dropped.
  level_generation: u64,
  request_generation: u64,
  sender: Sender<WeatherLoad>,
  receiver: Receiver<WeatherLoad>,
  lighting: RenderLighting,
  /// Whether `lighting` is the default one used while nothing plays, so an idle frame needs no comparison.
  is_default_lighting: bool,
  sent_report: Option<Option<WorldWeatherReport>>,
  report_due: Instant,
  workers: LoadWorkers,
}

impl ViewportWeather {
  pub(crate) fn new(now: Instant, workers: &LoadWorkers) -> Self {
    let (sender, receiver) = channel();

    Self {
      player: WeatherPlayer::default(),
      request: WeatherRequest {
        play: WorldWeatherPlay::None,
        transition: WorldWeatherTransition::Cut,
      },
      source: None,
      level: None,
      level_generation: 0,
      request_generation: 0,
      sender,
      receiver,
      lighting: WeatherLighting::of_noon(),
      is_default_lighting: true,
      sent_report: None,
      report_due: now,
      workers: workers.clone(),
    }
  }

  /// Returns the current lighting of the scene.
  pub(crate) fn get_lighting(&self) -> &RenderLighting {
    &self.lighting
  }

  pub(crate) fn get_player(&self) -> &WeatherPlayer {
    &self.player
  }

  pub(crate) fn get_player_mut(&mut self) -> &mut WeatherPlayer {
    &mut self.player
  }

  /// Returns the weather data of the shown level, once read.
  pub(crate) fn get_level(&self) -> Option<&Arc<WorldLevelWeather>> {
    self.level.as_ref()
  }

  /// Switches to the weather of another level, or of none.
  ///
  /// Nothing plays until the scene has read the level's weather data (`advance`); the last request then plays over it.
  pub(crate) fn show(&mut self, source: Option<Arc<dyn WorldLevelSource>>) {
    self.level_generation += 1;
    self.level = None;
    self.player.take(None, WorldWeatherTransition::Cut);
    self.source = source;
  }

  /// Reads cycles from `source`, a newer source of the shown level, from now on.
  ///
  /// The level's weather data follows the scene, which reads it again when a reload names the weather.
  pub(crate) fn follow(&mut self, source: Arc<dyn WorldLevelSource>) {
    self.source = Some(source);
  }

  /// Takes the level's weather data from the scene when it was read anew, and plays the last request over it, keeping
  /// the clock. During a reload the old data plays on.
  fn follow_level(&mut self, level: Option<&Arc<WorldLevelWeather>>) {
    let Some(level) = level.filter(|level| !self.level.as_ref().is_some_and(|held| Arc::ptr_eq(held, level))) else {
      return;
    };

    // A cycle still being read for the previous data is dropped when it arrives.
    self.level_generation += 1;
    self.level = Some(Arc::clone(level));
    self.request.transition = WorldWeatherTransition::Cut;
    self.start();
  }

  /// Plays another weather from now on.
  pub(crate) fn play(&mut self, play: WorldWeatherPlay, transition: WorldWeatherTransition) {
    self.request = WeatherRequest { play, transition };
    self.request_generation += 1;
    self.start();
  }

  pub(crate) fn set_control(&mut self, control: WorldWeatherControl) {
    self.player.set_control(control);
  }

  pub(crate) fn seek(&mut self, time: f32) {
    self.player.seek(time);
  }

  pub(crate) fn follow_clock(&mut self, clock: Option<WorldHostClock>) {
    self.player.follow_clock(clock);
  }

  pub(crate) fn play_effect(&mut self, name: Option<&str>) {
    self.player.play_effect(name);
  }

  /// Takes the level data and cycles that were read, advances the clock by a frame, and updates the lighting.
  ///
  /// `view` is the camera position in engine space, `thunder` allows strikes, and `is_up` tells whether a lighting's
  /// skies are loaded.
  pub(crate) fn advance(
    &mut self,
    now: Instant,
    view: [f32; 3],
    thunder: ThunderPlay,
    level: Option<&Arc<WorldLevelWeather>>,
    is_up: impl FnMut(&RenderLighting) -> bool,
  ) {
    self.follow_level(level);

    while let Ok(load) = self.receiver.try_recv() {
      self.take(load);
    }

    if let Some(lighting) = self.player.advance(now, view, thunder, is_up) {
      self.lighting = lighting;
      self.is_default_lighting = false;
    } else if !self.player.is_playing() && !self.is_default_lighting {
      self.lighting = WeatherLighting::of_noon();
      self.is_default_lighting = true;
    }
  }

  /// Takes the weather report when it changed, at most once per [`REPORT_INTERVAL`], with the ambient effects near the
  /// camera.
  ///
  /// The inner value is `None` while nothing plays.
  pub(crate) fn take_report(
    &mut self,
    now: Instant,
    ambient: Option<WorldAmbientReport>,
  ) -> Option<Option<WorldWeatherReport>> {
    if now < self.report_due {
      return None;
    }

    // Wait a full interval even when nothing changed, so a still weather is not mixed every frame.
    self.report_due = now + REPORT_INTERVAL;

    let report: Option<WorldWeatherReport> = self
      .player
      .report()
      .map(|report| WorldWeatherReport { ambient, ..report });

    if self.sent_report.as_ref() == Some(&report) {
      return None;
    }

    self.sent_report = Some(report.clone());

    Some(report)
  }

  /// Plays a cycle read for the current level and request; a read for another one is dropped.
  fn take(
    &mut self,
    WeatherLoad {
      level,
      request,
      transition,
      read,
    }: WeatherLoad,
  ) {
    if level != self.level_generation || request != self.request_generation {
      return;
    }

    match (read, &self.level) {
      (Ok(keyframes), Some(weather)) => {
        let played: PlayedWeather = PlayedWeather::cycle(keyframes, Arc::clone(weather));

        self.player.take(Some(played), transition);
      }
      (Err(error), _) => log::warn!("The weather cycle cannot be played: {error}"),
      _ => {}
    }
  }

  /// Starts the request over the level's weather data, reading a cycle first; does nothing until that data is read.
  fn start(&mut self) {
    let (Some(source), Some(level)) = (&self.source, &self.level) else {
      return;
    };
    let WeatherRequest { play, transition } = &self.request;

    match play {
      WorldWeatherPlay::None => self.player.take(None, *transition),
      WorldWeatherPlay::Keyframe { keyframe } => {
        let played: PlayedWeather = PlayedWeather::keyframe(keyframe.as_ref().clone(), Arc::clone(level));

        self.player.take(Some(played), *transition);
      }
      WorldWeatherPlay::Cycle { name } => {
        let (sender, source, name, transition) = (self.sender.clone(), Arc::clone(source), name.clone(), *transition);
        let (level, request) = (self.level_generation, self.request_generation);

        let inputs: Vec<LoadNode<()>> = source.launch_inputs(&self.workers, WorldLevelRead::Weather);

        self.workers.after(&[&inputs], move |workers| {
          workers.submit(LoadPriority::Normal, move || {
            xrf_profiler::scope!("read weather cycle");

            let read = source.read_weather_cycle(&name);

            let _ = sender.send(WeatherLoad {
              level,
              request,
              transition,
              read,
            });
          });
        });
      }
    }
  }
}
