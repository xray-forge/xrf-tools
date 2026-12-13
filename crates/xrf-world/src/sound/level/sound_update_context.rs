use std::time::Instant;

use xrf_math::glam::Vec3;
use xrf_renderer_contract::{CameraJumps, RenderSceneId, RenderViewSequenceCapture, RenderViewportId};

use crate::contract::sound::world_sound_toggles::WorldSoundToggles;
use crate::sound::weather::rain_frame::RainFrame;
use crate::sound::weather::thunder_sound::ThunderSound;
use crate::weather::weather_ambients::WeatherAmbients;

/// What the viewport a scene is heard by gives its sound for a frame: one drawing a sequence of the scene, else the
/// listening viewport where it shows the scene, else the one driving it.
#[derive(Clone, Copy)]
pub(crate) struct SoundUpdateContext<'a> {
  pub scene: RenderSceneId,
  /// The frame's moment, which strikes are stamped by.
  pub at: Instant,
  /// Whether the scene is heard.
  pub is_audible: bool,
  /// Whether its host holds its sound, as a paused game does: its schedules stand still and what plays falls silent
  /// where it stands, both going on from there once let go.
  pub is_held: bool,
  /// Whether its room is the one the mixer's single reverb follows ([`ListenerRoom`]).
  ///
  /// [`ListenerRoom`]: crate::sound::level::listener_room::ListenerRoom
  pub is_room_heard: bool,
  /// The camera, in engine space: where it stands, where it looks, which way is up.
  pub eye: Vec3,
  pub forward: Vec3,
  pub up: Vec3,
  /// The viewport heard, and the jumps its camera made to stand where it does: the listener crosses each jump, and a
  /// change of viewport, at no speed.
  pub heard: RenderViewportId,
  pub jumps: CameraJumps,
  /// Milliseconds of the day the viewport's weather stands at.
  pub game_time: u32,
  pub toggles: WorldSoundToggles,
  /// The ambients its weather plays between, none while nothing plays.
  pub ambients: Option<&'a WeatherAmbients>,
  pub rain: RainFrame,
  /// The strikes the viewport's weather thundered with since its last frame.
  pub thunder: &'a [ThunderSound],
  /// The sequence the viewport draws the scene's frame at, none on the frames' clock.
  pub sequence: Option<RenderViewSequenceCapture>,
}
