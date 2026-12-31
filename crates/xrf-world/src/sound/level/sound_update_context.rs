use std::time::Instant;

use xrf_math::glam::Vec3;
use xrf_renderer_contract::{CameraJumps, RenderSceneId, RenderViewSequenceCapture, RenderViewportId};

use crate::contract::sound::world_sound_toggles::WorldSoundToggles;
use crate::sound::schedule::hosted_sound::HostedSound;
use crate::sound::weather::rain_frame::RainFrame;
use crate::sound::weather::thunder_sound::ThunderSound;
use crate::weather::weather_ambients::WeatherAmbients;

/// Inputs of a scene's sound for a frame, from the viewport that hears it.
///
/// That is the viewport drawing a sequence of the scene, else the listening one if it shows the scene, else the driver.
#[derive(Clone, Copy)]
pub(crate) struct SoundUpdateContext<'a> {
  pub scene: RenderSceneId,
  /// Time of the frame, on which strikes are stamped.
  pub at: Instant,
  /// Whether the scene is heard.
  pub is_audible: bool,
  /// Whether the host holds the sound, as a paused game does: schedules wait and playing sounds fall silent in place
  /// until it is released.
  pub is_held: bool,
  /// Whether the mixer's single reverb follows this scene's room ([`ListenerRoom`]).
  ///
  /// [`ListenerRoom`]: crate::sound::level::listener_room::ListenerRoom
  pub is_room_heard: bool,
  /// Camera position, view direction and up vector, in engine space.
  pub eye: Vec3,
  pub forward: Vec3,
  pub up: Vec3,
  /// Viewport heard, and the jumps of its camera; the listener has no velocity across a jump or a change of viewport.
  pub heard: RenderViewportId,
  pub jumps: CameraJumps,
  /// Time of day of the viewport's weather, in milliseconds.
  pub game_time: u32,
  pub toggles: WorldSoundToggles,
  /// Ambients the weather plays between; `None` while nothing plays.
  pub ambients: Option<&'a WeatherAmbients>,
  pub rain: RainFrame,
  /// Thunder strikes of the viewport's weather since its last frame.
  pub thunder: &'a [ThunderSound],
  /// Sounds of the scene's host that last this frame.
  pub hosted: &'a [HostedSound<'a>],
  /// Sequence the viewport draws; `None` on the frames' clock.
  pub sequence: Option<RenderViewSequenceCapture>,
}
