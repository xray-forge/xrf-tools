use std::time::Duration;

use serde_json::{Value, json};
use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_health::{BoneProtections, CreatureCondition, HitImmunities, SkinArmor};

use crate::read::inspect::game_inspect_damage_model::GameInspectDamageModel;
use crate::read::inspect::game_inspect_damage_model_reading::GameInspectDamageModelReading;

/// A spared stalker of rank factor 0.9 taking every kind whole, armoured at the default 0.1.
fn stalker() -> GameInspectDamageModel {
  GameInspectDamageModel {
    condition: CreatureCondition {
      health_hit_part: 0.5,
      killing_hit_threshold: 0.3,
      last_chance_health: 0.05,
      invulnerable_time: Duration::from_millis(1500),
    },
    rank_factor: Some(0.9),
    immunities: HitImmunities::default(),
    is_visual_immunities: true,
    protections: Some(BoneProtections::default()),
    skin: None,
    spared_until: Some(420),
  }
}

#[test]
fn tells_a_stalkers_condition_last_chance_rank_immunities_and_armour() {
  assert_eq!(
    stalker().describe(),
    [
      "loses 0.50 of a hit's power as health",
      "a killing hit above health 0.30 leaves it at 0.05, unharmed for 1500 ms",
      "spared harm until tick 420",
      "its rank takes hits by 0.90",
      "immunities from its visual: every kind taken whole",
      "bone armour 0.00 by default, a stopped bullet keeping 0.10, AP scale 1.00",
    ]
  );
}

#[test]
fn groups_weakened_immunities_and_bones_by_armour_a_few_to_a_line() {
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
    model.describe()[4..],
    [
      "immunities from its visual:",
      "  burn 0.50, shock 0.50, chemical_burn 0.50, radiation 0.50",
      "  telepatic 0.50",
      "bone armour 0.00 by default, a stopped bullet keeping 0.20, AP scale 1.00",
      "bone armour 0.20 on 1 bone:",
      "  head",
      "bone armour 0.40 on 2 bones:",
      "  pelvis, spine",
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
    ..stalker()
  };

  assert_eq!(
    monster.describe()[1..],
    [
      "no last chance",
      "immunities from its section: every kind taken whole",
      "hide armour 0.20, a stopped bullet keeping 0.10",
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
}
