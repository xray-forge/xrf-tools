use serde::Serialize;
use xray_level::LevelEnvModifier;

use crate::objects::LevelSoundWindow;

/// Placement data beyond position and shapes.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum LevelPlacementDetails {
  /// Planted particle system, by effect or group.
  Particles { effect: String },
  /// Static sound (`SStaticSound`) with its windows of game hours, play length and pause.
  Sound {
    sound: String,
    volume: f32,
    frequency: f32,
    active: LevelSoundWindow,
    play: LevelSoundWindow,
    pause: LevelSoundWindow,
  },
  /// Names of the reverb environments outside and inside a box.
  SoundEnvironment { outer: String, inner: String },
  /// Volumetric fog volume: its profile under `$game_config$` and its obstacle count.
  FogVolume { profile: String, obstacles: u32 },
  /// Environment modifier (`CEnvModifier`): the weather values it applies and its power at the centre, fading to zero
  /// at its radius.
  EnvModifier {
    power: f32,
    far_plane: f32,
    fog_color: [f32; 3],
    fog_density: f32,
    ambient: [f32; 3],
    sky_color: [f32; 3],
    hemi_color: [f32; 3],
    affects: Vec<String>,
  },
  /// Multiplayer respawn point: role, team, game type mask, and item preset, empty for other roles.
  RespawnPoint {
    role: String,
    team: u8,
    game_types: u16,
    profile: String,
  },
}

impl From<&LevelEnvModifier> for LevelPlacementDetails {
  fn from(modifier: &LevelEnvModifier) -> Self {
    Self::EnvModifier {
      power: modifier.power,
      far_plane: modifier.far_plane,
      fog_color: modifier.fog_color.to_array(),
      fog_density: modifier.fog_density,
      ambient: modifier.ambient.to_array(),
      sky_color: modifier.sky_color.to_array(),
      hemi_color: modifier.hemi_color.to_array(),
      affects: modifier.get_used_parameters().into_iter().map(str::to_owned).collect(),
    }
  }
}
