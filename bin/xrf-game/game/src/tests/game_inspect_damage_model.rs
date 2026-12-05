use std::time::Duration;

use serde_json::{Value, json};
use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_health::{BoneProtections, CreatureCondition, CreatureWounds, HitImmunities, HitKind, SkinArmor};

use crate::read::inspect::game_inspect_damage_model::GameInspectDamageModel;
use crate::read::inspect::game_inspect_damage_model_reading::GameInspectDamageModelReading;

/// A spared stalker of rank factor 0.9 taking every kind whole, armoured at the default 0.1, bleeding from a spine
/// wound of 0.5.
fn stalker() -> GameInspectDamageModel {
  let mut wounds: CreatureWounds = CreatureWounds::default();

  wounds.open(Some("bip01_spine"), (HitKind::FireWound, 0.5));

  GameInspectDamageModel {
    condition: CreatureCondition {
      health_hit_part: 0.5,
      killing_hit_threshold: 0.3,
      last_chance_health: 0.05,
      invulnerable_time: Duration::from_millis(1500),
      bleeding_rate: 0.01,
      bleeding_factor: 1.0,
      wound_healing_rate: 0.002,
      min_wound_size: 0.01,
      health_restore_rate: 0.00003,
    },
    rank_factor: Some(0.9),
    immunities: HitImmunities::default(),
    is_visual_immunities: true,
    protections: Some(BoneProtections::default()),
    skin: None,
    spared_until: Some(420),
    wounds,
  }
}

#[test]
fn tells_a_stalkers_condition_last_chance_wounds_rank_immunities_and_armour() {
  assert_eq!(
    stalker().describe(),
    [
      "hit share 0.50, last chance above 0.30: left at 0.05 for 1500 ms, spared to tick 420",
      "bleeding 0.0050/game s: bip01_spine 0.500",
      "bleeds 0.0100 × wound size, regains 0.00003/game s",
      "wounds heal 0.0020/game s, close below 0.0100",
      "rank ×0.90",
      "immunities (visual): all whole",
      "armour (visual): 0.00 elsewhere",
      "  stopped bullet keeps 0.10, AP scale 1.00",
    ]
  );
}

#[test]
fn counts_bones_by_armour_and_lists_weakened_immunities_a_few_to_a_line() {
  let file: ConfigFile = ConfigFile::parse(
    "system.ltx",
    "[immunities]\nburn_immunity = 0.5\nshock_immunity = 0.5\nchemical_burn_immunity = 0.5\nradiation_immunity = \
     0.5\ntelepatic_immunity = 0.5\nwound_immunity = 1\nfire_wound_immunity = 1\nstrike_immunity = 1\n\
     explosion_immunity = 1\n[protection]\nhit_fraction_npc = 0.2\nspine = 1, 0.4\nhead = 1, 0.2\npelvis = 1, 0.4\n",
  )
  .expect("parsed");
  let mut issues: ConfigIssues = ConfigIssues::default();
  let model: GameInspectDamageModel = GameInspectDamageModel {
    immunities: HitImmunities::read(&mut file.read_section("immunities", &mut issues).expect("the section")),
    protections: Some(BoneProtections::read(
      &mut file.read_section("protection", &mut issues).expect("the section"),
    )),
    ..stalker()
  };

  assert_eq!(
    model.describe()[5..],
    [
      "immunities (visual): burn 0.50, shock 0.50, chemical_burn 0.50, radiation 0.50",
      "  telepatic 0.50",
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
    is_visual_immunities: false,
    protections: None,
    skin: Some(SkinArmor {
      armor: 0.2,
      hit_fraction: 0.1,
    }),
    spared_until: None,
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
      "immunities (section): all whole",
      "hide armour 0.20, stopped bullet keeps 0.10",
    ]
  );

  let reading: Value = serde_json::to_value(GameInspectDamageModelReading::of(&monster)).expect("serialized");

  assert_eq!(reading["immunitiesSource"], json!("section"));
  assert_eq!(reading["immunities"]["fire_wound_immunity"], json!(1.0));
  assert_eq!(
    reading["skinArmor"].as_f64().map(|armor| (armor * 100.0).round()),
    Some(20.0)
  );
  assert_eq!(
    (&reading["boneArmor"], &reading["sparedUntilTick"]),
    (&Value::Null, &Value::Null)
  );
  assert_eq!(reading["wounds"], json!([]));
  assert_eq!(reading["bleedingPerGameS"].to_string(), "0.0", "no negative zero");

  let model: GameInspectDamageModel = stalker();
  let reading: Value = serde_json::to_value(GameInspectDamageModelReading::of(&model)).expect("serialized");

  assert_eq!(reading["wounds"], json!([{ "bone": "bip01_spine", "size": 0.5 }]));
  assert_eq!(reading["bleedingPerGameS"], json!(0.005_f32));
}
