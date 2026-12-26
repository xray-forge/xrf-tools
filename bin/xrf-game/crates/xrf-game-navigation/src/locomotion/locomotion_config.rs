use std::f32::consts::PI;

use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_config::{ConfigFile, ConfigIssues, ConfigReader, ConfigValue};
use xrf_math::glam::Vec3;

use crate::locomotion::locomotion_settings::LocomotionSettings;

/// Locomotion settings of every creature section of `system.ltx`, read once as a game starts and shared. Stalkers read
/// their `movement_speeds` section (`stalker_velocity_collection`), monsters their own velocities
/// (`CControlMovementBase`); a section giving no speed has none, and the creature is not walked.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(transparent)]
pub struct LocomotionConfig {
  sections: BTreeMap<String, LocomotionSettings>,
}

impl LocomotionConfig {
  /// Stalker key naming the section of its movement speeds.
  pub const MOVEMENT_SPEEDS_KEY: &'static str = "movement_speeds";

  /// Stalker walking speed key in its movement speeds section.
  pub const STALKER_WALK_KEY: &'static str = "free_stand_walk_forward";

  /// Stalker running speed key in its movement speeds section.
  pub const STALKER_RUN_KEY: &'static str = "free_stand_run_forward";

  /// Monster walking velocity key: linear and angular speeds, then path turning and two bounds.
  pub const MONSTER_WALK_KEY: &'static str = "Velocity_WalkFwdNormal";

  /// Monster running velocity key, laid out as the walking one.
  pub const MONSTER_RUN_KEY: &'static str = "Velocity_RunFwdNormal";

  /// Monster acceleration key while it is calm, as every creature sent somewhere is.
  pub const MONSTER_ACCELERATION_KEY: &'static str = "Accel_Calm";

  /// Key of a creature's first box, half its size along each side.
  pub const BOX_SIZE_KEY: &'static str = "ph_box0_size";

  /// Acceleration in metres a second each second of a stalker, which no config key gives, and of a monster naming
  /// none: at a run in a second.
  pub const DEFAULT_ACCELERATION: f32 = 4.0;

  /// Radius in metres of a section naming no box.
  pub const DEFAULT_RADIUS: f32 = 0.35;

  /// Stalker turning speed in radians a second, which no stalker config key gives: half a turn a second.
  pub const STALKER_ROTATION_RATE: f32 = PI;

  /// Reads the settings of every section of `system` naming movement speeds or a monster's walking velocity. Missing or
  /// invalid values are issues in `issues`, and a section without a walking speed is left out.
  pub fn read(system: &ConfigFile, issues: &mut ConfigIssues) -> Self {
    let mut sections: BTreeMap<String, LocomotionSettings> = BTreeMap::new();
    // Many stalker sections share one speeds section, read once.
    let mut speeds: BTreeMap<&str, Option<LocomotionSettings>> = BTreeMap::new();

    for name in system.get_section_names() {
      let Some(mut section) = system.read_section(name, issues) else {
        continue;
      };

      if !section.has(Self::MOVEMENT_SPEEDS_KEY) && !section.has(Self::MONSTER_WALK_KEY) {
        continue;
      }

      let radius: f32 = Self::read_radius(&mut section);
      let settings: Option<LocomotionSettings> = if let Some(speeds_name) = section.get_text(Self::MOVEMENT_SPEEDS_KEY)
      {
        if let Some(settings) = speeds.get(speeds_name) {
          *settings
        } else {
          let settings: Option<LocomotionSettings> = system
            .require_section(speeds_name, issues)
            .and_then(|mut section| Self::read_stalker(&mut section));

          speeds.insert(speeds_name, settings);
          settings
        }
      } else {
        Self::read_monster(&mut section)
      };

      if let Some(settings) = settings {
        sections.insert(String::from(name), LocomotionSettings { radius, ..settings });
      }
    }

    Self { sections }
  }

  /// Returns the settings of creature section `section`; `None` when it gives no walking speed.
  pub fn get(&self, section: &str) -> Option<&LocomotionSettings> {
    self.sections.get(section)
  }

  /// Returns every section with settings, in name order.
  pub fn iter(&self) -> impl Iterator<Item = (&str, &LocomotionSettings)> {
    self
      .sections
      .iter()
      .map(|(section, settings)| (section.as_str(), settings))
  }

  /// Returns the count of sections with settings.
  pub fn len(&self) -> usize {
    self.sections.len()
  }

  pub fn is_empty(&self) -> bool {
    self.sections.is_empty()
  }

  /// Reads a stalker's speeds from its movement speeds `section`, turning at [`Self::STALKER_ROTATION_RATE`]; running
  /// at the walking speed when no running speed reads.
  fn read_stalker(section: &mut ConfigReader<'_, '_>) -> Option<LocomotionSettings> {
    let walk: Option<f32> = section.require(Self::STALKER_WALK_KEY);
    let walk: f32 = Self::check_speed(section, Self::STALKER_WALK_KEY, walk)?;
    let run: Option<f32> = section.require(Self::STALKER_RUN_KEY);
    let run: f32 = Self::check_speed(section, Self::STALKER_RUN_KEY, run).unwrap_or(walk);

    Some(LocomotionSettings {
      max_walk_speed: walk,
      max_run_speed: run,
      acceleration: Self::DEFAULT_ACCELERATION,
      rotation_rate: Self::STALKER_ROTATION_RATE,
      radius: Self::DEFAULT_RADIUS,
    })
  }

  /// Reads a monster's speeds from its velocities in `section`, turning at its walking angular speed; running at the
  /// walking speed when no running velocity reads.
  fn read_monster(section: &mut ConfigReader<'_, '_>) -> Option<LocomotionSettings> {
    let [walk, rotation_rate] = Self::read_velocity(section, Self::MONSTER_WALK_KEY)?;
    let walk: f32 = Self::check_speed(section, Self::MONSTER_WALK_KEY, Some(walk))?;
    let rotation_rate: f32 = Self::check_speed(section, Self::MONSTER_WALK_KEY, Some(rotation_rate))?;
    let run: f32 = Self::read_velocity(section, Self::MONSTER_RUN_KEY)
      .and_then(|[run, _]| Self::check_speed(section, Self::MONSTER_RUN_KEY, Some(run)))
      .unwrap_or(walk);
    let acceleration: Option<f32> = section.read(Self::MONSTER_ACCELERATION_KEY);
    let acceleration: f32 =
      Self::check_speed(section, Self::MONSTER_ACCELERATION_KEY, acceleration).unwrap_or(Self::DEFAULT_ACCELERATION);

    Some(LocomotionSettings {
      max_walk_speed: walk,
      max_run_speed: run,
      acceleration,
      rotation_rate,
      radius: Self::DEFAULT_RADIUS,
    })
  }

  /// Reads the radius of the body a creature `section`'s first box gives, its narrower half width, as its collision
  /// capsule is sized; [`Self::DEFAULT_RADIUS`] without a box of one.
  fn read_radius(section: &mut ConfigReader<'_, '_>) -> f32 {
    section
      .read::<Vec3>(Self::BOX_SIZE_KEY)
      .map(|size| size.x.min(size.z))
      .filter(|radius| *radius > 0.0)
      .unwrap_or(Self::DEFAULT_RADIUS)
  }

  /// Reads the linear and angular speeds that velocity `key` starts with; `None` with an issue when missing or not a
  /// list of numbers.
  fn read_velocity(section: &mut ConfigReader<'_, '_>, key: &str) -> Option<[f32; 2]> {
    let Some(text) = section.get_text(key) else {
      section.push_key(key, "is missing");

      return None;
    };
    let numbers: Vec<f32> = match text.split(',').map(f32::parse).collect::<Result<Vec<f32>, String>>() {
      Ok(numbers) => numbers,
      Err(reason) => {
        section.push_key(key, reason);

        return None;
      }
    };

    match numbers.as_slice() {
      [linear, angular, ..] => Some([*linear, *angular]),
      _ => {
        section.push_key(key, format!("'{text}' is not a linear and an angular speed"));

        None
      }
    }
  }

  /// Returns `speed` read from `key` when it is a number above 0; an issue when it is not.
  fn check_speed(section: &mut ConfigReader<'_, '_>, key: &str, speed: Option<f32>) -> Option<f32> {
    let speed: f32 = speed?;

    if speed.is_finite() && speed > 0.0 {
      return Some(speed);
    }

    section.push_key(key, format!("{speed} is no speed above 0"));

    None
  }
}
