use xrf_math::glam::Vec3;

use crate::lighting::weather::render_clouds::RenderClouds;

/// Sky of the two keyframes around the current time (`$user$sky0`, `$user$sky1`).
#[derive(Clone, Debug, PartialEq)]
pub struct RenderSky {
  /// `sky_texture` cube of each keyframe, or `None` for one that names none.
  pub textures: [Option<String>; 2],
  /// `#small` irradiance cube of each keyframe, which lights the hemisphere (`env_s0`, `env_s1`).
  pub environments: [Option<String>; 2],
  /// Blend from the first keyframe to the second, from 0 to 1 (`L_ambient.w`).
  pub blend: f32,
  /// `sky_color`: multiplier of the cubes.
  pub color: Vec3,
  /// Scale of the cubes and their colour where the sky itself is shown; traced reflections of it take the colour alone.
  pub brightness: f32,
  /// Whether the sky is shown through the tonemap's curve. Linear lighting always shows it so.
  pub is_tonemapped: bool,
  /// `sky_rotation`, in radians around the vertical.
  pub rotation: f32,
  pub clouds: RenderClouds,
  /// Lens flare that the nearer keyframe names by `sun`, as `CEnvDescriptorMixer::lerp` picks it, or `None`.
  pub sun: Option<String>,
}
