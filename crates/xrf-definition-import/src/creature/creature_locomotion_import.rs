use std::f32::consts::PI;

use xrf_ltx::Section;

use crate::creature::creature_sections::CreatureSections;
use crate::creature::shared_definition::SharedDefinition;

/// How fast a creature section moves and turns: a stalker by the `movement_speeds` section it names
/// (`stalker_velocity_collection`), a monster by its own velocities (`CControlMovementBase`).
pub(crate) struct CreatureLocomotionImport;

impl CreatureLocomotionImport {
  pub(crate) const KIND: &'static str = "creature_locomotion";

  /// Turning speed of a stalker, which no key gives: half a turn a second.
  const STALKER_TURN_RATE: f32 = PI;

  /// Acceleration of a stalker, which no key gives, and of a monster naming none.
  const DEFAULT_ACCELERATION: f32 = 4.0;

  /// Reads the locomotion of creature section `name`; `None` for one that gives no walking speed.
  pub(crate) fn read(sections: &mut CreatureSections<'_>, name: &str, section: &Section) -> Option<SharedDefinition> {
    if section.contains_key("movement_speeds") {
      let speeds_name: &str = section.get("movement_speeds")?.trim();
      let speeds: &Section = sections.find_named(name, section, "movement_speeds", "it stays where it is")?;
      let walk: f32 = Self::read_speed(sections, speeds_name, speeds, "free_stand_walk_forward", 0)?;
      let run: Option<f32> = Self::read_speed(sections, speeds_name, speeds, "free_stand_run_forward", 0);

      return Some(Self::create(walk, run, None, Self::STALKER_TURN_RATE));
    }

    section.get("Velocity_WalkFwdNormal")?;

    let walk: f32 = Self::read_speed(sections, name, section, "Velocity_WalkFwdNormal", 0)?;
    let turn_rate: f32 = Self::read_speed(sections, name, section, "Velocity_WalkFwdNormal", 1)?;
    let run: Option<f32> = Self::read_speed(sections, name, section, "Velocity_RunFwdNormal", 0);
    let acceleration: Option<f32> = section
      .get("Accel_Calm")
      .and_then(|_| Self::read_speed(sections, name, section, "Accel_Calm", 0));

    Some(Self::create(walk, run, acceleration, turn_rate))
  }

  fn create(walk: f32, run: Option<f32>, acceleration: Option<f32>, turn_rate: f32) -> SharedDefinition {
    let mut locomotion: SharedDefinition = SharedDefinition::default();

    locomotion.push("", "walk_speed", walk);

    if let Some(run) = run {
      locomotion.push_unless("", "run_speed", run, &walk);
    }

    if let Some(acceleration) = acceleration {
      locomotion.push_unless("", "acceleration", acceleration, &Self::DEFAULT_ACCELERATION);
    }

    locomotion.push("", "turn_rate", turn_rate);

    locomotion
  }

  /// Returns number `index` of the list `key` of `section`, named `name`; `None`, noted, for one that is no speed
  /// above 0.
  fn read_speed(
    sections: &mut CreatureSections<'_>,
    name: &str,
    section: &Section,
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
