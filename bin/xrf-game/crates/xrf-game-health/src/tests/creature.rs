use xrf_definition::DefinitionIssues;
use xrf_game_contract::CreatureType;
use xrf_game_objects::EntityName;

use crate::config::health_configs::HealthConfigs;
use crate::definition::bone_hit_scale::BoneHitScale;
use crate::definition::creature_condition::CreatureCondition;
use crate::definition::creature_health_definition::CreatureHealthDefinition;
use crate::definition::defined_creature::DefinedCreature;
use crate::definition::hit_immunities::HitImmunities;
use crate::definition::skin_armor::SkinArmor;
use crate::tests::fixtures::{configs, read_healths};

#[test]
fn reads_the_factors_of_rank() {
  let configs: HealthConfigs = configs();

  assert!((configs.get_ranks().novice - 1.2).abs() < 1e-6);
  assert!((configs.get_ranks().experienced - 0.8).abs() < 1e-6);
}

#[test]
fn counts_a_hit_by_the_zone_of_its_bone_in_any_case_and_else_by_the_default() {
  let configs: HealthConfigs = configs();
  let stalker: &DefinedCreature = configs.get(&EntityName::new("stalker")).expect("the stalker");
  let body: BoneHitScale = BoneHitScale { hit: 0.75, wound: 0.5 };

  assert_eq!(
    stalker.health.hit_scales.get(Some("BIP01_HEAD")),
    BoneHitScale { hit: 4.0, wound: 1.0 }
  );
  assert_eq!(stalker.health.hit_scales.get(Some("bip01_spine")), body);
  assert_eq!(stalker.health.hit_scales.get(None), body);
}

#[test]
fn takes_every_damage_type_whole_but_what_immunities_name() {
  let configs: HealthConfigs = configs();
  let immunities: &HitImmunities = &configs
    .get(&EntityName::new("stalker"))
    .expect("the stalker")
    .immunities;

  assert_eq!(immunities.factors.iter().collect::<Vec<_>>(), [("bullet", &0.5)]);
  assert_eq!(
    (immunities.factors.get("bullet"), immunities.factors.get("burn")),
    (Some(&0.5), None)
  );
}

#[test]
fn defaults_a_health_left_out_to_what_a_creature_starts_with() {
  let (healths, issues) = read_healths("[creature_health.plain]\n");
  let plain: DefinedCreature = healths.find(CreatureType::Monster, "plain", None).expect("read");

  assert!(issues.is_empty(), "{issues:?}");
  assert_eq!(*plain.health, CreatureHealthDefinition::default());
  assert_eq!(*plain.immunities, HitImmunities::default());
  assert!(healths.find(CreatureType::Monster, "missing", None).is_none());
  assert!(healths.find(CreatureType::Monster, "plain", Some("missing")).is_none());
}

#[test]
fn warns_of_a_limp_that_ends_below_where_it_begins() {
  for (end, warnings) in [(0.1, 1), (0.3, 0)] {
    let (_, issues) = read_healths(&format!(
      "[creature_health.boar]\ncondition.limp.begin = 0.2\ncondition.limp.end = {end}\n"
    ));

    assert_eq!(issues.count_failures(), 0, "{issues:?}");
    assert_eq!(issues.iter().count(), warnings, "{issues:?}");
  }
}

#[test]
fn spares_a_creature_the_longest_time_for_one_past_counting() {
  let endless: CreatureCondition = CreatureCondition {
    invulnerable_time: f32::MAX,
    ..CreatureCondition::default()
  };
  let configs: HealthConfigs = configs();
  let boar: &DefinedCreature = configs.get(&EntityName::new("boar")).expect("the boar");

  assert_eq!(boar.health.condition.get_invulnerable_time().as_millis(), 1000);
  assert_eq!(endless.get_invulnerable_time(), std::time::Duration::MAX);
}

#[test]
fn fails_a_group_of_no_bones_and_a_bone_in_two_groups() {
  let issues: DefinitionIssues = read_healths(
    "[creature_health.boar.hit_scales]\ngroups.1.bones = head\ngroups.1.hit = 2\ngroups.1.wound = 1\n\
     groups.2.bones = spine, Head\ngroups.2.hit = 1\ngroups.2.wound = 1\ngroups.3.hit = 1\ngroups.3.wound = 1\n",
  )
  .1;
  let told: Vec<String> = issues.iter().map(ToString::to_string).collect();

  assert_eq!(issues.count_failures(), 2, "{told:?}");
  assert!(
    told.iter().any(|issue| issue.contains("covers 'Head' again")),
    "{told:?}"
  );
  assert!(
    told.iter().any(|issue| issue.contains("hit_scales.groups.3.bones")),
    "{told:?}"
  );
}

#[test]
fn takes_bullets_through_a_hide_by_piercing() {
  let skin: SkinArmor = SkinArmor {
    armor: 0.3,
    hit_fraction: 0.2,
  };

  assert_eq!(skin.take(1.0, 0.2), (0.2, false));
  assert_eq!(skin.take(1.0, 0.6), (0.5, true));
  assert_eq!(
    skin.take(1.0, 0.33).0,
    0.2,
    "a share under the fraction keeps the fraction"
  );
  assert_eq!(
    SkinArmor::default().take(1.0, 1.0),
    (0.1, false),
    "no hide stops every bullet to its fraction"
  );
}
