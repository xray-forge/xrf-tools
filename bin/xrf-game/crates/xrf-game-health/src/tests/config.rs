use xrf_game_contract::HitKind;

use crate::config::bone_hit_scale::BoneHitScale;
use crate::config::creature_health_config::CreatureHealthConfig;
use crate::config::creature_hunger::CreatureHunger;
use crate::config::creature_limp::CreatureLimp;
use crate::config::health_configs::HealthConfigs;
use crate::config::skin_armor::SkinArmor;
use crate::tests::fixtures::configs;

#[test]
fn reads_living_creature_sections_only() {
  let configs: HealthConfigs = configs();

  assert_eq!(
    configs.count(),
    4,
    "the stalker, actor, boar and dog; the box has no condition"
  );
  assert!(configs.get("box").is_none());
  assert!((configs.get_ranks().novice - 1.2).abs() < 1e-6);
  assert!((configs.get_ranks().experienced - 0.8).abs() < 1e-6);
}

#[test]
fn reads_a_stalker_condition_damage_and_immunities() {
  let configs: HealthConfigs = configs();
  let stalker: &CreatureHealthConfig = configs.get("stalker").expect("the stalker");

  assert!(stalker.skin.is_none(), "a stalker has no hide");
  assert!((stalker.immunities.get(HitKind::FireWound) - 0.5).abs() < 1e-6);
  assert_eq!(
    stalker.hit_scales.get(Some("BIP01_HEAD")),
    BoneHitScale { hit: 4.0, wound: 1.0 }
  );
  assert_eq!(
    stalker.hit_scales.get(Some("bip01_spine")),
    BoneHitScale { hit: 0.75, wound: 0.5 }
  );
  assert_eq!(stalker.hit_scales.get(None), BoneHitScale { hit: 0.75, wound: 0.5 });
}

#[test]
fn reads_a_monster_hide_and_last_chance() {
  let configs: HealthConfigs = configs();
  let boar: &CreatureHealthConfig = configs.get("boar").expect("the boar");
  let dog: &CreatureHealthConfig = configs.get("dog").expect("the dog");

  assert_eq!(
    boar.skin,
    Some(SkinArmor {
      armor: 0.3,
      hit_fraction: 0.2
    })
  );
  assert_eq!(
    dog.skin,
    Some(SkinArmor::default()),
    "a monster without protections keeps the default hide"
  );
  assert!((boar.condition.health_hit_part - 0.5).abs() < 1e-6);
  assert!((boar.condition.killing_hit_threshold - 0.3).abs() < 1e-6);
  assert_eq!(boar.condition.invulnerable_time.as_millis(), 1000);
}

#[test]
fn takes_bullets_through_a_hide_by_piercing() {
  let skin: SkinArmor = SkinArmor {
    armor: 0.3,
    hit_fraction: 0.2,
  };

  assert_eq!(skin.take((1.0, 0.2)), (0.2, false));
  assert_eq!(skin.take((1.0, 0.6)), (0.5, true));
  assert_eq!(
    skin.take((1.0, 0.33)).0,
    0.2,
    "a share under the fraction keeps the fraction"
  );
  assert_eq!(
    SkinArmor::default().take((1.0, 1.0)),
    (0.1, false),
    "no hide stops every bullet to its fraction"
  );
}

#[test]
fn reads_hunger_for_the_actor_alone() {
  let configs: HealthConfigs = configs();
  let hunger = |section: &str| configs.get(section).and_then(|config| config.condition.hunger);

  assert!(
    hunger("stalker").is_none(),
    "a stalker's satiety keys are never read, as `CEntityCondition` reads none"
  );
  assert_eq!(
    hunger("actor"),
    Some(CreatureHunger {
      health_rate: 0.1,
      critical: 0.25
    })
  );
}

#[test]
fn reads_the_limp_of_an_actor_whose_section_holds_both_thresholds() {
  let configs: HealthConfigs = configs();
  let limp = |section: &str| configs.get(section).and_then(|config| config.condition.limp);

  assert_eq!(limp("actor"), Some(CreatureLimp { begin: 0.1, end: 0.2 }));
  assert!(limp("stalker").is_none());
}
