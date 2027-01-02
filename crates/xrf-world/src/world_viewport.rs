use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_math::glam::Vec3;
use xrf_renderer_contract::{
  RenderLighting, RenderSceneId, RenderSky, RenderViewFrame, RenderViewInput, RenderViewOptions,
  RenderViewSequenceCapture, RenderWind,
};
use xrf_visual::EngineSpace;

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

/// Shortest time between two published poses of a moving camera.
const POSE_INTERVAL: Duration = Duration::from_millis(100);

/// World of one viewport: its camera, the scene it shows, the level's weather as played here, and the state last
/// published to its page.
pub(crate) struct WorldViewport {
  pub camera: CameraController,
  pub weather: ViewportWeather,
  /// Scene shown here, shared with every viewport showing the same level.
  pub scene: Option<RenderSceneId>,
  /// View options and camera position (engine space) of the last draw, read by the scene this viewport drives.
  pub options: RenderViewOptions,
  pub eye: Vec3,
  /// Camera direction from `eye` at the last draw, in engine space.
  pub look: Vec3,
  /// Thunder strikes of the weather that the scene has not heard yet.
  pub thunders: Vec<ThunderSound>,
  /// Pose of the skinned models, kept across levels.
  pub pose: WorldModelPose,
  /// Parts of the world that play, and the spawn groups that stream in.
  pub toggles: WorldToggles,
  /// Sequence drawn this frame at its own time; `None` while drawing on the frames' clock.
  pub sequence: Option<RenderViewSequenceCapture>,
  /// Whether the host covers the picture, as a loading view does, so the driven level streams at load pace.
  pub is_covered: bool,
  /// Sky that the assets this viewport shows reflect, the same in any weather.
  asset_sky: Arc<RenderSky>,
  /// Clock of the weather and of the scene this viewport drives.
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
      asset_sky: Arc::new(WeatherLighting::get_noon_sky()),
      play: PlayClock::default(),
      sink: None,
      sent_pose: None,
      pose_due: now,
    }
  }

  /// Sets the page's channel, on which the camera pose and the weather are published.
  pub(crate) fn set_sink(&mut self, sink: Box<dyn WorldEventSink>) {
    self.sink = Some(sink);
  }

  /// Advances the camera and the weather by a frame, publishes what changed, and returns the frame's input.
  ///
  /// `ambient` is the scene's ambient effects for the weather report, and `level` the weather data the scene read. The
  /// camera moves on the frames' clock; the weather follows the play clock, which the host's pause holds and a sequence
  /// sets.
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
    // A host that runs the game's day drives the weather clock; otherwise the viewport does.
    self.weather.follow_clock(self.camera.get_clock());

    // Weather modifiers are weighed at the camera, in engine space; a fade waits for the skies it needs.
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
    // A strike is heard in the frame after it or never, so drop those no scene took, as while no GPU draws.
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

    // Fetch the skies of the next keyframe before the clock reaches it.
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
      asset_sky: Arc::clone(&self.asset_sky),
      lighting_cuts: self.weather.get_player().get_cuts(),
      weather: self.weather.get_level().map(|level| Arc::clone(&level.render)),
      clock_rate: self.weather.get_player().get_clock_rate(),
    }
  }

  /// Returns the play time for `now` on the frames' clock, which is behind it by every pause of the host.
  pub(crate) fn get_played(&self, now: Instant) -> Instant {
    self.play.get_played(now)
  }

  /// Returns the ambients of this frame's weather, for the ambient effects of a scene this viewport drives.
  pub(crate) fn get_ambient_frame(&self) -> Option<AmbientFrame<'_>> {
    self.weather.get_level().map(|level| AmbientFrame {
      ambients: self.weather.get_player().get_ambients(),
      level,
    })
  }

  /// Returns the rain and wind of the last weather mix, without rain while it is switched off.
  ///
  /// `hemi` is the sky openness at the scene's camera.
  pub(crate) fn get_rain_frame(&self, hemi: Option<f32>) -> RainFrame {
    let mix = self.weather.get_player().get_mix().filter(|_| self.toggles.is_rainy);

    RainFrame {
      density: mix.map_or(0.0, |mix| mix.rain_density),
      wind_strength: mix.map_or(0.0, |mix| RenderWind::get_strength_of(mix.wind_speed)),
      hemi,
    }
  }

  /// Returns the weather's time of day in milliseconds, `GetGameDayTimeMS`.
  pub(crate) fn get_game_time(&self) -> u32 {
    (self.weather.get_player().get_time() * 1000.0) as u32
  }

  /// Returns the frame's lighting under the toggles: no rain while it is off, and still trees and grass without wind.
  fn get_lighting(&self) -> RenderLighting {
    let mut lighting: RenderLighting = self.weather.get_lighting().clone();

    if !self.toggles.is_rainy {
      lighting.rain = None;
    }

    if !self.toggles.is_windy {
      lighting.tree_sway = None;
    }

    lighting
  }

  /// Publishes the camera pose when it changed, at most once per [`POSE_INTERVAL`]; the final pose of a motion is
  /// always published.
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
