use std::time::Duration;

use serde::Serialize;
use xrf_game_objects::ObjectRegistry;
use xrf_game_state::{GameProjectile, GameProjectileStage};
use xrf_math::glam::Vec3;

use crate::read::inspect::game_inspect_relative::GameInspectRelative;

/// Flight of an inspected projectile.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameInspectProjectile {
  /// Creature that its explosion is credited to; null once that is gone.
  pub(crate) owner: Option<GameInspectRelative>,
  pub(crate) stage: GameProjectileStage,
  /// Metres a second in engine space.
  pub(crate) velocity: [f32; 3],
  /// Seconds until its fuse ends it; null when only a contact does.
  pub(crate) fuse_left_s: Option<f32>,
  pub(crate) is_ended_by_contact: bool,
  /// Seconds its engine still burns, 0 once burnt out; null without an engine.
  pub(crate) burn_left_s: Option<f32>,
  /// Power of a blast's hit that sets it off; null when none does.
  pub(crate) detonation_power: Option<f32>,
}

impl GameInspectProjectile {
  /// Creates the description of `projectile`, with its owner found in `objects`.
  pub(crate) fn of(projectile: &GameProjectile, objects: &ObjectRegistry) -> Self {
    Self {
      owner: GameInspectRelative::find(objects, projectile.owner),
      stage: projectile.stage,
      velocity: projectile.velocity.to_array(),
      fuse_left_s: projectile.fuse_left.as_ref().map(Duration::as_secs_f32),
      is_ended_by_contact: projectile.is_ended_by_contact,
      burn_left_s: projectile.burn_left.as_ref().map(Duration::as_secs_f32),
      detonation_power: projectile.detonation_power,
    }
  }

  /// Describes its flight and owner, what ends it, and its engine if it has one.
  pub(crate) fn describe(&self) -> Vec<String> {
    let owner: String = self.owner.as_ref().map_or_else(
      || String::from("one now gone"),
      |owner| format!("{} {}", owner.id, owner.name),
    );
    let mut lines: Vec<String> = vec![format!(
      "{} at {:.1} m/s, thrown by {owner}",
      self.stage.get_name(),
      Vec3::from_array(self.velocity).length()
    )];

    lines.extend(self.fuse_left_s.map(|left| format!("its fuse ends it in {left:.1} s")));

    if self.is_ended_by_contact {
      lines.push(String::from("the first thing it hits ends it"));
    }

    lines.push(self.detonation_power.map_or_else(
      || String::from("no blast sets it off"),
      |power| format!("a blast of power {power} or more sets it off"),
    ));
    lines.extend(self.burn_left_s.map(|left| {
      if left > 0.0 {
        format!("its engine burns for {left:.1} s more")
      } else {
        String::from("its engine is burnt out")
      }
    }));

    lines
  }
}
