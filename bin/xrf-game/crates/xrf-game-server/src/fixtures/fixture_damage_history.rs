use xrf_game_attributes::ModifierOperation;

use crate::read::damage::game_attribute_gain::GameAttributeGain;
use crate::read::damage::game_harm_reading::GameHarmReading;
use crate::read::damage::game_hit_item_reading::GameHitItemReading;
use crate::read::damage::game_hit_step_reading::GameHitStepReading;
use crate::read::events::game_damage_history::GameDamageHistory;
use crate::read::events::game_damage_taken::GameDamageTaken;
use crate::read::inspect::game_inspect_modifier::GameInspectModifier;

/// Creates a history in which creature 1 fell at tick 10, creature 2 shot it through its vest at tick 20, and
/// creature 2 stood in radiation at tick 30.
pub fn damage_history() -> GameDamageHistory {
  let mut history: GameDamageHistory = GameDamageHistory::default();
  let step = |stage: &'static str, power: f32| GameHitStepReading {
    stage,
    item_id: None,
    item_entity: None,
    items: Vec::new(),
    power,
  };
  let fall: GameDamageTaken = GameDamageTaken {
    object_id: 1,
    attacker_id: 1,
    weapon_id: None,
    damage_type: String::from("impact"),
    bone: None,
    zones: Vec::new(),
    power: 0.25,
    armor_piercing: 0.0,
    harm: GameHarmReading {
      steps: Vec::new(),
      power_left: 0.25,
      health_lost: 0.25,
      stamina_lost: 0.0,
      added: None,
      wound: 0.0,
    },
    target_state: GameDamageTaken::ALIVE,
    health: 0.75,
  };

  history.keep(10, fall.clone());
  history.keep(
    20,
    GameDamageTaken {
      attacker_id: 2,
      weapon_id: Some(7),
      damage_type: String::from("bullet"),
      bone: Some(String::from("bip01_spine")),
      zones: vec![String::from("body"), String::from("torso")],
      power: 1.0,
      armor_piercing: 0.5,
      harm: GameHarmReading {
        steps: vec![
          GameHitStepReading {
            item_id: Some(12),
            item_entity: Some(String::from("vest")),
            ..step("worn_armor", 0.5)
          },
          GameHitStepReading {
            items: vec![GameHitItemReading {
              item_id: 13,
              item_entity: String::from("charm"),
              modifier: GameInspectModifier {
                attribute: String::from("protection_bullet"),
                operation: ModifierOperation::Add,
                magnitude: 0.25,
              },
            }],
            ..step("protection", 0.25)
          },
          step("damage_taken", 0.125),
        ],
        power_left: 0.125,
        health_lost: 0.125,
        stamina_lost: 0.0625,
        added: None,
        wound: 0.5,
      },
      health: 0.625,
      ..fall
    },
  );
  history.keep(
    30,
    GameDamageTaken {
      object_id: 2,
      attacker_id: 9,
      damage_type: String::from("radiation"),
      harm: GameHarmReading {
        health_lost: 0.0,
        added: Some(GameAttributeGain {
          attribute: String::from("radiation"),
          amount: 0.25,
        }),
        ..fall.harm.clone()
      },
      health: 1.0,
      ..fall
    },
  );

  history
}
