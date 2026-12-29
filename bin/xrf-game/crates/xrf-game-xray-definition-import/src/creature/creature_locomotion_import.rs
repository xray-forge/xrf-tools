use std::f32::consts::PI;

use xrf_game_definition::{DefinitionWriter, WrittenDefinition};
use xrf_game_navigation::CreatureLocomotionDefinition;

use crate::creature::creature_sections::CreatureSections;
use crate::import::config_section::ConfigSection;

/// Import of a creature's movement and turning speeds.
///
/// A stalker's come from its `movement_speeds` section (`stalker_velocity_collection`), a monster's from its own
/// velocities (`CControlMovementBase`).
pub(crate) struct CreatureLocomotionImport;

impl CreatureLocomotionImport {
  /// Turning speed of a stalker, half a turn a second, in radians a second. No key gives it.
  const STALKER_TURN_RATE: f32 = PI;

  /// Acceleration of a stalker, which no key gives, and of a monster without one, in metres a second squared.
  const DEFAULT_ACCELERATION: f32 = 4.0;

  /// Reads the locomotion of creature section `name`, or returns `None` when it gives no walking speed.
  pub(crate) fn read(
    sections: &mut CreatureSections<'_>,
    name: &str,
    section: ConfigSection<'_>,
  ) -> Option<WrittenDefinition> {
    if section.contains_key("movement_speeds") {
      let speeds_name: &str = section.get("movement_speeds")?.trim();
      let speeds: ConfigSection<'_> = sections.find_named(name, section, "movement_speeds", "it stays where it is")?;
      let walk: f32 = Self::read_speed(sections, speeds_name, speeds, "free_stand_walk_forward", 0)?;
      let run: Option<f32> = Self::read_speed(sections, speeds_name, speeds, "free_stand_run_forward", 0);

      return Some(Self::create(
        walk,
        run,
        Self::DEFAULT_ACCELERATION,
        Self::STALKER_TURN_RATE,
      ));
    }

    section.get("Velocity_WalkFwdNormal")?;

    let walk: f32 = Self::read_speed(sections, name, section, "Velocity_WalkFwdNormal", 0)?;
    let turn_rate: f32 = Self::read_speed(sections, name, section, "Velocity_WalkFwdNormal", 1)?;
    let run: Option<f32> = Self::read_speed(sections, name, section, "Velocity_RunFwdNormal", 0);
    let acceleration: f32 = section
      .get("Accel_Calm")
      .and_then(|_| Self::read_speed(sections, name, section, "Accel_Calm", 0))
      .unwrap_or(Self::DEFAULT_ACCELERATION);

    Some(Self::create(walk, run, acceleration, turn_rate))
  }

  fn create(walk: f32, run: Option<f32>, acceleration: f32, turn_rate: f32) -> WrittenDefinition {
    let mut locomotion: DefinitionWriter = DefinitionWriter::new::<CreatureLocomotionDefinition>();

    locomotion.write("walk_speed", walk);

    // A running speed equal to walking is the default.
    if let Some(run) = run.filter(|run| *run != walk) {
      locomotion.write("run_speed", run);
    }

    locomotion.write("acceleration", acceleration);
    locomotion.write("turn_rate", turn_rate);

    locomotion.finish()
  }

  /// Returns number `index` of the list `key` in `section`, named `name`, or `None` with a note when it is not above 0.
  fn read_speed(
    sections: &mut CreatureSections<'_>,
    name: &str,
    section: ConfigSection<'_>,
    key: &str,
    index: usize,
  ) -> Option<f32> {
    let speed: Option<f32> = section
      .get(key)
      .and_then(|text| text.split(',').nth(index)?.trim().parse().ok())
      .filter(|speed: &f32| speed.is_finite() && *speed > 0.0);

    if speed.is_none() {
      sections.note(name, key, "gives no speed above 0, so it is left out");
    }

    speed
  }
}
