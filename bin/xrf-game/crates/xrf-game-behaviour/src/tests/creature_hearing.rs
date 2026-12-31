use xrf_game_contract::SoundKind;

use crate::perception::hearing::creature_hearing::CreatureHearing;
use crate::perception::hearing::sound_factors::SoundFactors;

#[test]
fn weighs_each_sound_by_the_factor_of_what_makes_it() {
  let hearing: CreatureHearing = CreatureHearing {
    threshold: 0.0,
    factors: SoundFactors {
      weapon: 2.0,
      item: 3.0,
      creature: 5.0,
      world: 7.0,
    },
    ..CreatureHearing::default()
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
    (SoundKind::Explosion, 2.0),
  ] {
    assert_eq!(hearing.weigh(kind, 500.0, 0.5), Some(0.5 * factor), "{kind:?}");
  }
}

#[test]
fn notices_a_sound_at_the_threshold_and_none_under_it() {
  let hearing: CreatureHearing = CreatureHearing {
    threshold: 0.5,
    factors: SoundFactors {
      weapon: 2.0,
      ..SoundFactors::default()
    },
    ..CreatureHearing::default()
  };

  assert_eq!(hearing.weigh(SoundKind::Step, 1.0, 0.5), Some(0.5));
  assert_eq!(hearing.weigh(SoundKind::Step, 1.0, 0.49), None);
  assert_eq!(
    hearing.weigh(SoundKind::WeaponReload, 1.0, 0.25),
    Some(0.5),
    "weighed by its factor first"
  );
}

#[test]
fn hears_a_shot_and_an_explosion_whole_where_told_to_and_nothing_past_its_distance() {
  let hearing: CreatureHearing = CreatureHearing {
    threshold: 0.5,
    max_distance: Some(10.0),
    is_shot_whole: true,
    ..CreatureHearing::default()
  };

  assert_eq!(hearing.weigh(SoundKind::WeaponShot, 10.0, 0.01), Some(1.0));
  assert_eq!(hearing.weigh(SoundKind::Explosion, 10.0, 0.01), Some(1.0));
  assert_eq!(hearing.weigh(SoundKind::WeaponShot, 10.1, 0.9), None);
  assert_eq!(hearing.weigh(SoundKind::WeaponReload, 10.0, 0.6), Some(0.6));
  assert_eq!(hearing.weigh(SoundKind::Step, 10.1, 0.9), None);
}
