use xrf_game_config::ConfigFile;
use xrf_game_contract::SoundKind;

use crate::perception::creature_perception_config::CreaturePerceptionConfig;
use crate::perception::hearing::creature_hearing::CreatureHearing;
use crate::perception::perception_configs::PerceptionConfigs;

fn read(system: &str) -> PerceptionConfigs {
  PerceptionConfigs::read(&ConfigFile::parse("system.ltx", system).expect("the configs"))
}

#[test]
fn reads_how_many_hits_and_sounds_each_section_remembers_thirty_two_where_it_names_none() {
  let configs: PerceptionConfigs = read(
    "[stalker]\nDynamicHitCount = 8\nDynamicSoundsCount = 16\n[deaf]\nDynamicHitCount = 0\nDynamicSoundsCount = 0\n\
     [broken]\nDynamicHitCount = many\n[boar]\nclass = SM_BOARW\n",
  );

  for (section, hits, sounds) in [
    ("stalker", 8, 16),
    ("deaf", 0, 0),
    ("broken", 32, 32),
    ("boar", 32, 32),
    ("unknown", 32, 32),
  ] {
    let config: &CreaturePerceptionConfig = configs.get(section);

    assert_eq!((config.hits, config.sounds), (hits, sounds), "{section}");
  }
}

#[test]
fn reads_a_stalkers_factors_from_the_section_it_names_its_own_by_default() {
  let configs: PerceptionConfigs = read(
    "[stalker]\nsound_threshold = 0.08\nsound_perceive_section = perceive\nweapon = 7\n\
     [perceive]\nweapon = 3\nnpc = 0.5\nworld = 0.25\n\
     [loner]\nsound_threshold = 0.5\nitem = 4\n[lost]\nsound_perceive_section = missing\n",
  );
  let stalker = |threshold: f32, weapon: f32, item: f32, npc: f32, world: f32| CreatureHearing::Stalker {
    threshold,
    weapon,
    item,
    npc,
    world,
  };

  for (section, hearing) in [
    ("stalker", stalker(0.08, 3.0, 1.0, 0.5, 0.25)),
    ("loner", stalker(0.5, 10.0, 4.0, 1.0, 1.0)),
    ("lost", stalker(0.05, 10.0, 1.0, 1.0, 1.0)),
    ("unknown", stalker(0.05, 10.0, 1.0, 1.0, 1.0)),
  ] {
    assert_eq!(configs.get(section).hearing, hearing, "{section}");
  }
}

#[test]
fn reads_a_section_naming_a_monsters_threshold_as_a_monsters() {
  let configs: PerceptionConfigs =
    read("[dog]\nSoundThreshold = 0.04\nmax_hear_dist = 100\nweapon = 7\n[rat]\nSoundThreshold = 0.1\n");

  for (section, threshold, max_distance) in [("dog", 0.04, 100.0), ("rat", 0.1, f32::INFINITY)] {
    assert_eq!(
      configs.get(section).hearing,
      CreatureHearing::Monster {
        threshold,
        max_distance
      },
      "{section}"
    );
  }
}

#[test]
fn weighs_a_stalkers_sounds_by_the_factor_of_each_family_they_are_of() {
  let hearing: CreatureHearing = CreatureHearing::Stalker {
    threshold: 0.0,
    weapon: 2.0,
    item: 3.0,
    npc: 5.0,
    world: 7.0,
  };

  for (kind, factor) in [
    (SoundKind::Step, 5.0),
    (SoundKind::Collision, 7.0),
    (SoundKind::WeaponDraw, 6.0),
    (SoundKind::WeaponHolster, 6.0),
    (SoundKind::WeaponShot, 2.0),
    (SoundKind::WeaponEmptyClick, 2.0),
    (SoundKind::WeaponReload, 2.0),
    (SoundKind::ItemUse, 3.0),
  ] {
    assert_eq!(hearing.weigh(kind, 500.0, 0.5), Some(0.5 * factor), "{kind:?}");
  }
}

#[test]
fn keeps_a_sound_at_the_threshold_and_none_under_it() {
  let stalker: CreatureHearing = CreatureHearing::Stalker {
    threshold: 0.5,
    weapon: 2.0,
    item: 1.0,
    npc: 1.0,
    world: 1.0,
  };
  let monster: CreatureHearing = CreatureHearing::Monster {
    threshold: 0.5,
    max_distance: 10.0,
  };

  for hearing in [stalker, monster] {
    assert_eq!(hearing.weigh(SoundKind::Step, 1.0, 0.5), Some(0.5), "{hearing:?}");
    assert_eq!(hearing.weigh(SoundKind::Step, 1.0, 0.49), None, "{hearing:?}");
  }

  assert_eq!(
    stalker.weigh(SoundKind::WeaponReload, 1.0, 0.25),
    Some(0.5),
    "weighed by its factor first"
  );
}

#[test]
fn gives_a_monster_a_shot_at_full_strength_and_nothing_past_its_distance() {
  let monster: CreatureHearing = CreatureHearing::Monster {
    threshold: 0.5,
    max_distance: 10.0,
  };

  assert_eq!(monster.weigh(SoundKind::WeaponShot, 10.0, 0.01), Some(1.0));
  assert_eq!(monster.weigh(SoundKind::WeaponShot, 10.1, 0.9), None);
  assert_eq!(monster.weigh(SoundKind::WeaponReload, 10.0, 0.6), Some(0.6));
  assert_eq!(monster.weigh(SoundKind::Step, 10.1, 0.9), None);
}
