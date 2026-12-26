use std::sync::Arc;

use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_definition::{Definition, DefinitionLoader};

use crate::monster::creature_attack_kind::CreatureAttackKind;
use crate::monster::monster_jump::MonsterJump;
use crate::monster::monster_strike::MonsterStrike;

/// Attacks that creatures of a sort make with their bodies.
#[derive(Clone, Debug, Default, Definition, PartialEq, Serialize)]
#[definition(kind = CreatureAttackKind)]
pub struct CreatureAttackDefinition {
  /// Strikes made on the ground, used in turn.
  pub strikes: Vec<MonsterStrike>,
  /// Leap at a target that no strike reaches; without it, the creature never leaps.
  pub jump: Option<MonsterJump>,
}

impl CreatureAttackDefinition {
  /// Reads every attack of `loader` by name.
  ///
  /// A range whose greatest value is below its least is a failure, and an attack with neither strikes nor a leap is a
  /// warning.
  pub fn read_all(loader: &mut DefinitionLoader) -> BTreeMap<String, Arc<Self>> {
    let attacks: BTreeMap<String, Arc<Self>> = loader.read_shared();

    for (name, attack) in &attacks {
      if attack.strikes.is_empty() && attack.jump.is_none() {
        loader.push_warning::<Self>(name, "has neither strikes nor a jump, so its creatures strike nothing");
      }

      for (index, MonsterStrike { reach, .. }) in attack.strikes.iter().enumerate() {
        for (field, range) in [("max_yaw", reach.get_yaw()), ("max_pitch", reach.get_pitch())] {
          if range.is_empty() {
            let path: String = format!("strikes.{}.reach.{field}", index + 1);

            loader.push_failure::<Self>(name, &path, "is below the least, so the strike reaches nothing");
          }
        }
      }

      if attack
        .jump
        .as_ref()
        .is_some_and(|jump| jump.max_distance < jump.min_distance)
      {
        loader.push_failure::<Self>(name, "jump.max_distance", "is below the least, so it never leaps");
      }
    }

    attacks
  }
}
