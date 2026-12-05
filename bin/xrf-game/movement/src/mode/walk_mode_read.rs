use xrf_game_config::ConfigReader;
use xrf_math::glam::Vec3;
use xrf_physics::CharacterControllerSettings;

use crate::mode::walk_mode::WalkMode;

impl WalkMode {
  /// Config section of actor movement.
  pub const ACTOR_SECTION: &'static str = "actor";

  /// Reads walking from the tree's `[actor]` (`CActor::Load`): acceleration, pace factors, air control, jump, eye,
  /// crash speeds, box heights and mass. Missing or invalid keys are issues and keep Anomaly's values, except strafe
  /// factors, which default to 1.
  pub fn read(section: &mut ConfigReader<'_, '_>) -> Self {
    let defaults: Self = Self::default();
    let mode: Self = Self {
      walk_accel: section.require_or("walk_accel", defaults.walk_accel),
      run: section.require_or("run_coef", defaults.run),
      run_back: section.require_or("run_back_coef", defaults.run_back),
      walk_back: section.require_or("walk_back_coef", defaults.walk_back),
      sprint: section.require_or("sprint_koef", defaults.sprint),
      crouch: section.require_or("crouch_coef", defaults.crouch),
      climb: section.require_or("climb_coef", defaults.climb),
      walk_strafe: section.read_or("walk_strafe_coef", 1.0),
      run_strafe: section.read_or("run_strafe_coef", 1.0),
      sprint_strafe: section.read_or("sprint_strafe_coef", 1.0),
      air_control: section.require_or("air_control_param", defaults.air_control),
      jump_speed: section.require_or("jump_speed", defaults.jump_speed),
      crouch_height: Self::read_box_height(section, "ph_box1_size").unwrap_or(defaults.crouch_height),
      low_height: Self::read_box_height(section, "ph_box2_size").unwrap_or(defaults.low_height),
      eye_factor: section.require_or("camera_height_factor", defaults.eye_factor),
      crash_speed_min: section.require_or("ph_crash_speed_min", defaults.crash_speed_min),
      crash_speed_max: section.require_or("ph_crash_speed_max", defaults.crash_speed_max),
      character: CharacterControllerSettings {
        height: Self::read_box_height(section, "ph_box0_size").unwrap_or(defaults.character.height),
        mass: section.require_or("ph_mass", defaults.character.mass),
        ..defaults.character
      },
      ..defaults
    };

    log::info!(
      "Walking as [{}]: runs at {:.2} m/s, walks at {:.2}, sprints at {:.2}, crouches at {:.2}, jumps at {} m/s",
      Self::ACTOR_SECTION,
      mode.get_speed(mode.run),
      mode.get_speed(1.0),
      mode.get_speed(mode.run * mode.sprint),
      mode.get_speed(mode.run * mode.crouch),
      mode.jump_speed
    );

    mode
  }

  /// Reads the height of box `key` as twice its vertical half-extent (`0.30, 0.90, 0.30` is 1.8 m); `None` with an
  /// issue for zero height.
  fn read_box_height(section: &mut ConfigReader<'_, '_>, key: &str) -> Option<f32> {
    let half: Vec3 = section.require(key)?;

    if half.y <= 0.0 {
      section.push_key(key, "sizes a box of no height");

      return None;
    }

    Some(half.y * 2.0)
  }
}
