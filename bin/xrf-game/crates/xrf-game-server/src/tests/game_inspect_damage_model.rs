use serde_json::{Value, json};
use xrf_collections::BTreeMap;
use xrf_game_contract::DamageTypes;
use xrf_game_health::{
  ArmorBullets, ArmorDefinition, ArmorPlate, CreatureCondition, CreatureWounds, DamageTypeValues, HitImmunitiesSource,
  SkinArmor,
};
use xrf_game_objects::{EntityName, ObjectId};

use crate::read::inspect::game_inspect_armor::GameInspectArmor;
use crate::read::inspect::game_inspect_damage_model::GameInspectDamageModel;
use crate::read::inspect::game_inspect_damage_model_reading::GameInspectDamageModelReading;

/// Returns `factor` as the immunity to each of `damage_types`.
fn immunities(damage_types: &[&str], factor: f32) -> Vec<(String, f32)> {
  damage_types
    .iter()
    .map(|damage_type| (String::from(*damage_type), factor))
    .collect()
}

fn values(damage_type: &str, value: f32) -> DamageTypeValues {
  DamageTypeValues::from(BTreeMap::from([(String::from(damage_type), value)]))
}

/// Returns a visual's armour with a plate of its own over each of `bones`.
fn visual_armor(hit_fraction: f32, bones: &[(&str, f32)]) -> ArmorDefinition {
  ArmorDefinition {
    bullets: ArmorBullets {
      hit_fraction,
      piercing_scale: 1.0,
      default_armor: 0.0,
      plates: bones
        .iter()
        .map(|(bone, armor)| ArmorPlate {
          bones: vec![String::from(*bone)],
          armor: *armor,
        })
        .collect(),
      piercing_bands: None,
    },
    protection: DamageTypeValues::default(),
    wear: DamageTypeValues::default(),
  }
}

fn stalker() -> GameInspectDamageModel {
  let mut wounds: CreatureWounds = CreatureWounds::default();
  let bullet: DamageTypes = DamageTypes::new([String::from("bullet")]);

  wounds.open(Some("bip01_spine"), bullet.find("bullet").expect("declared"), 0.5);

  GameInspectDamageModel {
    condition: CreatureCondition {
      health_share: 0.5,
      stamina_share: 0.5,
      killing_hit_threshold: 0.3,
      last_chance_health: 0.05,
      invulnerable_time: 1.5,
      bleeding_rate: 0.01,
      bleeding_factor: 1.0,
      wound_healing_rate: 0.002,
      min_wound_size: 0.01,
      health_restore_rate: 0.00003,
      ..CreatureCondition::default()
    },
    rank_factor: Some(0.9),
    immunities: immunities(&["cut", "bullet"], 1.0),
    immunities_source: HitImmunitiesSource::Visual,
    damage_taken: 1.0,
    visual_armor: Some(visual_armor(0.1, &[])),
    skin: None,
    armors: Vec::new(),
    spared_until: Some(420),
    last_attacker: Some(ObjectId::of_index(7)),
    wounds,
  }
}

fn armors(condition: f32) -> Vec<GameInspectArmor> {
  let bullets = |hit_fraction: f32, plates: Vec<ArmorPlate>| ArmorBullets {
    hit_fraction,
    piercing_scale: 0.8,
    default_armor: 0.0,
    plates,
    piercing_bands: None,
  };

  vec![
    GameInspectArmor {
      item: ObjectId::of_index(5),
      entity: EntityName::new("vest_outfit"),
      condition,
      slot: String::from("outfit"),
      definition: ArmorDefinition {
        bullets: bullets(
          0.4,
          vec![ArmorPlate {
            bones: vec![String::from("bip01_spine"), String::from("bip01_pelvis")],
            armor: 0.5,
          }],
        ),
        protection: values("impact", 0.2),
        wear: values("bullet", 0.5),
      },
    },
    GameInspectArmor {
      item: ObjectId::of_index(6),
      entity: EntityName::new("bandana"),
      condition: 1.0,
      slot: String::from("helmet"),
      definition: ArmorDefinition {
        bullets: bullets(1.0, Vec::new()),
        protection: DamageTypeValues::default(),
        wear: DamageTypeValues::default(),
      },
    },
  ]
}

#[test]
fn tells_the_outfit_and_helmet_worn_and_reads_them_for_agents() {
  let model: GameInspectDamageModel = GameInspectDamageModel {
    visual_armor: None,
    armors: armors(0.7),
    ..stalker()
  };

  assert_eq!(
    model.describe()[6..],
    [
      "outfit vest_outfit at 0.70, armour: 0.50 on 2, 0.00 elsewhere",
      "  stopped bullet keeps 0.40, AP scale 0.80",
      "helmet bandana at 1.00, armour: none",
    ]
  );

  let reading: Value = serde_json::to_value(GameInspectDamageModelReading::of(&model)).expect("serialized");
  let outfit: &Value = &reading["armors"][0];

  assert_eq!(
    (&outfit["slot"], &outfit["entity"], &reading["armors"][1]["slot"]),
    (&json!("outfit"), &json!("vest_outfit"), &json!("helmet"))
  );
  assert_eq!(outfit["condition"], json!(0.7_f32));
  assert_eq!(outfit["protection"]["impact"], json!(0.2_f32));
  assert_eq!(outfit["boneArmor"]["bip01_spine"], json!(0.5));
  assert_eq!(outfit["wear"]["bullet"], json!(0.5));
  assert_eq!(outfit["piercingBands"], Value::Null);
}

#[test]
fn tells_a_stalkers_condition_last_chance_wounds_rank_immunities_and_armour() {
  assert_eq!(
    stalker().describe(),
    [
      "hit share 0.50, last chance above 0.30: left at 0.05 for 1500 ms, spared to tick 420",
      "bleeding 0.0050/game s: bip01_spine 0.500; last hit by 7",
      "bleeds 0.0100 × wound size, regains 0.00003/game s",
      "wounds heal 0.0020/game s, close below 0.0100",
      "rank ×0.90",
      "immunities (visual): all whole",
      "armour (visual): none",
    ]
  );
}

#[test]
fn tells_a_last_chance_by_the_health_it_leaves() {
  let describe = |killing_hit_threshold: f32, last_chance_health: f32| -> String {
    let model: GameInspectDamageModel = GameInspectDamageModel {
      condition: CreatureCondition {
        killing_hit_threshold,
        last_chance_health,
        ..stalker().condition
      },
      ..stalker()
    };

    model.describe().remove(0)
  };

  assert!(describe(0.0, 0.1).contains("last chance above 0.00: left at 0.10"));
  assert!(
    describe(0.2, 0.0).contains("no last chance"),
    "it leaves none, so it dies"
  );
}

#[test]
fn tells_what_a_difficulty_sets_for_the_player() {
  let model: GameInspectDamageModel = GameInspectDamageModel {
    immunities_source: HitImmunitiesSource::Overrides,
    damage_taken: 0.8,
    ..stalker()
  };

  assert_eq!(
    model.describe()[5..7],
    ["immunities (difficulty): all whole", "damage taken (difficulty) ×0.80"]
  );

  let reading: Value = serde_json::to_value(GameInspectDamageModelReading::of(&model)).expect("serialized");

  assert_eq!(reading["immunitiesSource"], json!("difficulty"));
  assert_eq!(reading["damageTaken"], json!(0.8_f32));
}

#[test]
fn counts_bones_by_armour_and_lists_weakened_immunities_a_few_to_a_line() {
  let model: GameInspectDamageModel = GameInspectDamageModel {
    immunities: immunities(&["burn", "shock", "chemical", "radiation", "psychic"], 0.5),
    visual_armor: Some(visual_armor(0.2, &[("spine", 0.4), ("head", 0.2), ("pelvis", 0.4)])),
    ..stalker()
  };

  assert_eq!(
    model.describe()[5..],
    [
      "immunities (visual): burn 0.50, shock 0.50, chemical 0.50, radiation 0.50",
      "  psychic 0.50",
      "armour (visual): 0.40 on 2, 0.20 on 1, 0.00 elsewhere",
      "  stopped bullet keeps 0.20, AP scale 1.00",
    ]
  );
}

#[test]
fn tells_a_monsters_hide_and_reads_it_for_agents() {
  let monster: GameInspectDamageModel = GameInspectDamageModel {
    condition: CreatureCondition::default(),
    rank_factor: None,
    immunities_source: HitImmunitiesSource::Creature,
    visual_armor: None,
    skin: Some(SkinArmor {
      armor: 0.2,
      hit_fraction: 0.1,
    }),
    spared_until: None,
    last_attacker: None,
    wounds: CreatureWounds::default(),
    ..stalker()
  };

  assert_eq!(
    monster.describe(),
    [
      "hit share 1.00, no last chance",
      "no wounds",
      "bleeds 0.0000 × wound size, regains 0.00000/game s",
      "wounds heal 0.0000/game s, close below 0.0000",
      "immunities (creature): all whole",
      "hide armour 0.20, stopped bullet keeps 0.10",
    ]
  );

  let reading: Value = serde_json::to_value(GameInspectDamageModelReading::of(&monster)).expect("serialized");

  assert_eq!(reading["immunitiesSource"], json!("creature"));
  assert_eq!(reading["immunities"]["bullet"], json!(1.0));
  assert_eq!(
    reading["skinArmor"].as_f64().map(|armor| (armor * 100.0).round()),
    Some(20.0)
  );
  assert_eq!(
    (
      &reading["boneArmor"],
      &reading["sparedUntilTick"],
      &reading["lastAttackerId"]
    ),
    (&Value::Null, &Value::Null, &Value::Null)
  );
  assert_eq!(reading["wounds"], json!([]));
  assert_eq!(reading["bleedingPerGameS"].to_string(), "0.0", "no negative zero");

  let model: GameInspectDamageModel = stalker();
  let reading: Value = serde_json::to_value(GameInspectDamageModelReading::of(&model)).expect("serialized");

  assert_eq!(reading["wounds"], json!([{ "bone": "bip01_spine", "size": 0.5 }]));
  assert_eq!(reading["bleedingPerGameS"], json!(0.005_f32));
  assert_eq!(reading["lastAttackerId"], json!(7));
}
