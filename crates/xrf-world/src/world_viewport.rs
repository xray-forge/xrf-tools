use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_math::glam::Vec3;
use xrf_renderer_contract::{
  EngineSpace, RenderLighting, RenderSceneId, RenderViewFrame, RenderViewInput, RenderViewOptions,
  RenderViewSequenceCapture, RenderWind,
};

use crate::camera::camera_controller::CameraController;
use crate::contract::camera::world_camera_pose::WorldCameraPose;
use crate::contract::level::world_model_pose::WorldModelPose;
use crate::contract::weather::world_ambient_report::WorldAmbientReport;
use crate::contract::world_toggles::WorldToggles;
use crate::contract::world_viewport_event::WorldViewportEvent;
use crate::host::world_event_sink::WorldEventSink;
use crate::host::world_level_weather::WorldLevelWeather;
use crate::level::ambient::ambient_frame::AmbientFrame;
use crate::play_clock::PlayClock;
use crate::sound::weather::rain_frame::RainFrame;
use crate::sound::weather::thunder_sound::ThunderSound;
use crate::weather::thunder::strike_thunder::StrikeThunder;
use crate::weather::thunder::thunder_play::ThunderPlay;
use crate::weather::viewport_weather::ViewportWeather;
use crate::weather::weather_lighting::WeatherLighting;

/// How often a moving camera's pose is published.
const POSE_INTERVAL: Duration = Duration::from_millis(100);

/// One viewport's world: its camera, the scene it shows and that level's weather as it plays here, and what its page
/// was last told of them.
pub(crate) struct WorldViewport {
  pub camera: CameraController,
  pub weather: ViewportWeather,
  /// The scene it shows, shared with every viewport showing the same level.
  pub scene: Option<RenderSceneId>,
  /// What it was last drawn with, and where its camera stood then in engine space, which its scene reads when it
  /// drives it.
  pub options: RenderViewOptions,
  pub eye: Vec3,
  /// Where its camera looked from `eye` then, in engine space.
  pub look: Vec3,
  /// The strikes its weather thundered with that its scene has not heard yet.
  pub thunders: Vec<ThunderSound>,
  /// How its skinned models stand, whatever level it shows.
  pub pose: WorldModelPose,
  /// What of its world plays: the weather's rain, bolts and wind, the campfires, the ambient effects, and which spawn
  /// groups stream in.
  pub toggles: WorldToggles,
  /// The sequence it drew this frame at its own time, none while it draws on the frames' clock.
  pub sequence: Option<RenderViewSequenceCapture>,
  /// Whether its host covers its picture, as a loading view does: the level it drives streams at a load's pace.
  pub is_covered: bool,
  /// The time its world plays at, which its weather and the scene it drives run by.
  play: PlayClock,
  sink: Option<Box<dyn WorldEventSink>>,
  sent_pose: Option<WorldCameraPose>,
  pose_due: Instant,
}

impl WorldViewport {
  pub(crate) fn new(weather: ViewportWeather, now: Instant) -> Self {
    Self {
      camera: CameraController::default(),
      weather,
      scene: None,
      options: RenderViewOptions::default(),
      eye: Vec3::ZERO,
      look: Vec3::Z,
      thunders: Vec::new(),
      pose: WorldModelPose::default(),
      toggles: WorldToggles::default(),
      sequence: None,
      is_covered: false,
      play: PlayClock::default(),
      sink: None,
      sent_pose: None,
      pose_due: now,
    }
  }

  /// Gives it the page's channel, which its camera's pose and its weather are published on.
  pub(crate) fn set_sink(&mut self, sink: Box<dyn WorldEventSink>) {
    self.sink = Some(sink);
  }

  /// Moves the camera and the weather on a frame, publishes what changed, and answers the frame's input; `ambient` is
  /// where its scene's ambient effects stand, which its weather report carries, and `level` what its scene read every
  /// weather of the level plays with. The camera moves on the frames' clock; the weather by the time its world plays
  /// at, which its host's pause holds and a sequence sets.
  pub(crate) fn advance(
    &mut self,
    input: RenderViewInput<'_>,
    ambient: Option<WorldAmbientReport>,
    level: Option<&Arc<WorldLevelWeather>>,
  ) -> RenderViewFrame {
    let RenderViewInput {
      now,
      delta,
      height,
      options,
      skies,
      sequence,
    } = input;

    self.sequence = sequence;
    self.camera.update(now, delta, height);

    let played: Instant = match sequence {
      Some(_) => self.play.catch_up(now),
      None => self.play.advance(now, self.camera.get_pause()),
    };
    // A host running the game's day drives the weather's clock; the world's own cameras leave it to the viewport.
    self.weather.follow_clock(self.camera.get_clock());

    // The weather is weighed where the camera stands, in engine space; a fade waits for the skies it fades into.
    let position: Vec3 = self.camera.get_pose().position.into();
    let thunder: ThunderPlay = ThunderPlay::of(self.toggles.is_thundering && options.mode.is_lit);

    let eye: Vec3 = EngineSpace::mirror(position);

    self.eye = eye;
    self.look = EngineSpace::mirror(self.camera.get_pose().target.into()) - eye;
    self.options.clone_from(options);

    self
      .weather
      .advance(played, eye.to_array(), thunder, level, |lighting| {
        skies.request_sky(&lighting.sky)
      });
    // A strike is heard by the frame after it or by none, so one no scene's frame took, as while no GPU draws, goes.
    self.thunders.clear();
    self.thunders.extend(self.weather.get_player_mut().take_thunders().map(
      |StrikeThunder {
         bolt,
         position,
         distance,
       }| ThunderSound {
        bolt,
        position,
        distance,
        at: played,
      },
    ));

    // The keyframe the clock walks to next has its skies fetched before it is reached.
    if let Some(next) = self.weather.get_player().get_next() {
      for (reference, kind) in WeatherLighting::list_sky_textures(&next.descriptor) {
        skies.prefetch(&reference, kind);
      }
    }

    self.publish_pose(now);

    let steps: i32 = self.camera.take_speed_steps();

    if steps != 0 {
      self.send(WorldViewportEvent::FlySpeed { steps });
    }

    if let Some(report) = self.weather.take_report(now, ambient) {
      self.send(WorldViewportEvent::Weather { report });
    }

    RenderViewFrame {
      scene: self.scene,
      camera: self.camera.get_frame(),
      lighting: self.get_lighting(),
      lighting_cuts: self.weather.get_player().get_cuts(),
      weather: self.weather.get_level().map(|level| Arc::clone(&level.render)),
      clock_rate: self.weather.get_player().get_clock_rate(),
    }
  }

  /// The time its world plays at when the frames' clock stands at `now`: behind it by every pause of its host.
  pub(crate) fn get_played(&self, now: Instant) -> Instant {
    self.play.get_played(now)
  }

  /// What its weather's ambients play from this frame, for the ambient effects of a scene it drives.
  pub(crate) fn get_ambient_frame(&self) -> Option<AmbientFrame<'_>> {
    self.weather.get_level().map(|level| AmbientFrame {
      ambients: self.weather.get_player().get_ambients(),
      level,
    })
  }

  /// How hard its weather rains and blows as last mixed, no rain while it is switched off; `hemi` is how open the
  /// camera of the scene stands.
  pub(crate) fn get_rain_frame(&self, hemi: Option<f32>) -> RainFrame {
    let mix = self.weather.get_player().get_mix().filter(|_| self.toggles.is_rainy);

    RainFrame {
      density: mix.map_or(0.0, |mix| mix.rain_density),
      wind_strength: mix.map_or(0.0, |mix| RenderWind::get_strength_of(mix.wind_speed)),
      hemi,
    }
  }

  /// Milliseconds of the day its weather stands at, `GetGameDayTimeMS`.
  pub(crate) fn get_game_time(&self) -> u32 {
    (self.weather.get_player().get_time() * 1000.0) as u32
  }

  /// One frame's lighting as the toggles let it play: no rain while it is switched off, and trees and grass standing
  /// still without the wind.
  fn get_lighting(&self) -> RenderLighting {
    let mut lighting: RenderLighting = self.weather.get_lighting().clone();

    if !self.toggles.is_rainy {
      lighting.rain = None;
    }

    if !self.toggles.is_windy {
      lighting.trees = None;
    }

    lighting
  }

  /// Publishes the camera's pose when it changed, at most every [`POSE_INTERVAL`]; the last change of a motion is
  /// published at the next interval after it stops.
  fn publish_pose(&mut self, now: Instant) {
    if now < self.pose_due {
      return;
    }

    let pose: WorldCameraPose = self.camera.get_pose();

    if self.sent_pose != Some(pose) {
      self.sent_pose = Some(pose);
      self.pose_due = now + POSE_INTERVAL;
      self.send(WorldViewportEvent::Camera { pose });
    }
  }

  fn send(&self, event: WorldViewportEvent) {
    if let Some(sink) = &self.sink {
      sink.send(event);
    }
  }
}
