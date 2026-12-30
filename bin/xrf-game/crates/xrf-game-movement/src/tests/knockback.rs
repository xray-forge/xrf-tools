//! Throws bodies by the hits they take.

use xrf_collections::OrderedMap;
use xrf_game_contract::{Hit, HitKind};
use xrf_game_objects::{ObjectCreature, ObjectId};
use xrf_math::glam::Vec3;
use xrf_physics::PhysicsWorld;

use crate::knockback::body_build::BodyBuild;
use crate::knockback::knockback::Knockback;
use crate::knockback::knockback_context::KnockbackContext;
use crate::knockback::knockback_rule::KnockbackRule;
use crate::knockback::push::blast_push::BlastPush;
use crate::knockback::push::blow_push::BlowPush;
use crate::knockback::push::hit_push::HitPush;
use crate::knockback::push::shot_push::ShotPush;
use crate::knockdown::state::knockdown::Knockdown;
use crate::mode::movement_mode::MovementMode;
use crate::mover::Mover;
use crate::tests::fixture_bodies::FallScene;
use crate::tests::fixture_levels::floor;
use crate::tests::fixtures::{objects, player_id};

const MASS: f32 = 80.0;

const GOING: Vec3 = Vec3::new(1.0, 0.0, 2.0);

/// Rules of X-Ray's hit types, but the psychic one pushes nobody.
fn rule_of(kind: HitKind) -> KnockbackRule {
  KnockbackRule {
    push: match kind {
      HitKind::Explosion => HitPush::Blast(BlastPush { shove: 0.5 }),
      HitKind::Wound => HitPush::Blow(BlowPush {
        player_shove: 0.5,
        creature_shove: 3.0,
        knockdown: 3.0,
      }),
      HitKind::Telepatic => HitPush::None,
      _ => HitPush::Shot(ShotPush {
        creature_shove: 3.0,
        knockdown: 3.0,
      }),
    },
    stops_player: matches!(kind, HitKind::Shock | HitKind::Strike | HitKind::Wound),
  }
}

fn hit(kind: HitKind, impulse: f32) -> Hit {
  Hit {
    target: player_id(),
    owner: player_id(),
    weapon: None,
    bone: None,
    kind,
    power: 0.1,
    armor_piercing: 0.0,
    direction: Vec3::X,
    impulse,
  }
}

/// The hit also lifts the actor enough for 0.3 s in the air.
fn thrown(speed: f32) -> Vec3 {
  Vec3::new(speed, -PhysicsWorld::GRAVITY.y * 0.15, 0.0)
}

fn scene(mode: MovementMode, health: f32, air_time: f32, is_falling: bool) -> FallScene {
  let id: ObjectId = player_id();
  let mut scene: FallScene = FallScene::new(floor(), objects());

  scene.walk_player();
  scene.objects.set_creature(id, ObjectCreature { health });
  scene.movers.insert(
    id,
    Mover {
      velocity: GOING,
      ..Mover::new(mode)
    },
    0,
  );

  if mode == MovementMode::NavWalk {
    scene.bodies.remove(id);
  } else {
    scene.bodies.get_mut(id, 0).expect("a body").walk.air_time = air_time;
  }

  if !is_falling {
    scene.ragdolls.ragdoll = None;
  }

  scene
}

fn knock_back(scene: &mut FallScene, hits: &[Hit]) {
  knock_back_by(scene, hits, &rule_of);
}

fn knock_back_by(scene: &mut FallScene, hits: &[Hit], get_rule: &dyn Fn(HitKind) -> KnockbackRule) {
  Knockback::step(KnockbackContext {
    hits,
    asked: &OrderedMap::default(),
    knockdown: scene.lend(),
    get_rule,
    get_build: &|_| BodyBuild {
      mass: MASS,
      knockdown_speed: 1.0,
      fatal_factor: 6.0,
    },
    find_part: &|_, _| Some(0),
  })
  .expect("knocked back");
}

fn strike(mode: MovementMode, health: f32, air_time: f32, hits: &[Hit]) -> Mover {
  let mut scene: FallScene = scene(mode, health, air_time, false);

  knock_back(&mut scene, hits);

  scene.movers.get(player_id()).expect("the mover").clone()
}

fn find_fall(scene: &FallScene) -> Option<Vec3> {
  let down: &Knockdown = scene.knockdowns.get(player_id())?;

  Some(
    scene
      .ragdolls
      .ragdoll
      .as_ref()
      .expect("a ragdoll")
      .find_velocity(&down.list_parts()),
  )
}

#[test]
fn stops_the_actor_on_the_ground_and_throws_it_by_wounds_and_explosions_alone() {
  for (kind, air_time, velocity, launch) in [
    (HitKind::Wound, 0.0, Vec3::ZERO, Some(thrown(2.0))),
    (HitKind::Explosion, 0.0, GOING, Some(thrown(2.0))),
    (HitKind::Strike, 0.0, Vec3::ZERO, None),
    (HitKind::Shock, 0.0, Vec3::ZERO, None),
    (HitKind::FireWound, 0.0, GOING, None),
    (HitKind::Radiation, 0.0, GOING, None),
    (HitKind::Wound, 0.5, GOING, Some(Vec3::X * 2.0)),
    (HitKind::Strike, 0.5, GOING, None),
  ] {
    let mover: Mover = strike(MovementMode::Walk, 1.0, air_time, &[hit(kind, 160.0)]);

    assert_eq!((mover.velocity, mover.launch), (velocity, launch), "{kind:?}");
  }
}

#[test]
fn only_stops_the_actor_by_a_wound_that_hardly_pushes_or_pushes_nowhere() {
  let still: Hit = Hit {
    direction: Vec3::ZERO,
    ..hit(HitKind::Wound, 800.0)
  };

  for hit in [hit(HitKind::Wound, 20.0), still] {
    let mover: Mover = strike(MovementMode::Walk, 1.0, 0.0, &[hit]);

    assert_eq!((mover.velocity, mover.launch), (Vec3::ZERO, None));
  }
}

#[test]
fn throws_a_creature_by_a_blast_or_a_hard_hit_and_up_off_the_ground() {
  let throw = |kind: HitKind, speed: f32| strike(MovementMode::NavWalk, 1.0, 0.0, &[hit(kind, speed * MASS)]).launch;

  assert_eq!(throw(HitKind::FireWound, 2.0), None, "a bullet throws no man");
  assert_eq!(throw(HitKind::Wound, 2.9), None);
  assert_eq!(throw(HitKind::Explosion, 0.4), None);

  for (kind, speed) in [(HitKind::Wound, 5.0), (HitKind::Explosion, 1.0)] {
    let launch: Vec3 = throw(kind, speed).expect("it is thrown");

    assert!((launch.length() - speed).abs() < 1e-4 && launch.x > 0.0, "{launch}");
    assert!(launch.y > 0.25 * speed, "{launch} leaves the ground");
  }
}

#[test]
fn throws_by_the_hardest_hit_of_a_tick_no_faster_than_its_limit() {
  let mover: Mover = strike(
    MovementMode::Walk,
    1.0,
    0.0,
    &[
      hit(HitKind::Wound, 80.0),
      hit(HitKind::Wound, 240.0),
      hit(HitKind::Wound, 160.0),
    ],
  );

  assert_eq!(mover.launch, Some(thrown(3.0)));

  let mover: Mover = strike(MovementMode::Walk, 1.0, 0.0, &[hit(HitKind::Wound, 1800.0)]);

  assert_eq!(mover.launch, Some(thrown(Knockback::MOST_SPEED)));
}

#[test]
fn leaves_the_dead_and_the_flying_as_they_go() {
  for (mode, health) in [
    (MovementMode::NavWalk, 0.0),
    (MovementMode::Walk, 0.0),
    (MovementMode::Fly, 1.0),
  ] {
    let mover: Mover = strike(mode, health, 0.0, &[hit(HitKind::Explosion, 800.0)]);

    assert_eq!((mover.velocity, mover.launch), (GOING, None), "{mode:?}");
  }
}

#[test]
fn knocks_down_by_a_blast_past_the_bodys_threshold_and_any_other_hit_past_one_for_all() {
  for (mode, kind, speed, is_down) in [
    (MovementMode::NavWalk, HitKind::Explosion, 1.1, true),
    (MovementMode::NavWalk, HitKind::Explosion, 0.9, false),
    (MovementMode::NavWalk, HitKind::FireWound, 3.1, true),
    (MovementMode::NavWalk, HitKind::Wound, 2.9, false),
    (MovementMode::Walk, HitKind::Wound, 3.1, true),
    (MovementMode::Walk, HitKind::FireWound, 9.0, false),
    (MovementMode::Walk, HitKind::Explosion, 1.1, true),
    (MovementMode::Fly, HitKind::Explosion, 9.0, false),
  ] {
    let mut scene: FallScene = scene(mode, 1.0, 0.0, true);

    knock_back(&mut scene, &[hit(kind, speed * MASS)]);
    assert_eq!(
      find_fall(&scene).is_some(),
      is_down,
      "{mode:?} by {kind:?} at {speed} m/s"
    );
  }
}

#[test]
fn only_shoves_one_that_got_up_lately() {
  let mut scene: FallScene = scene(MovementMode::Walk, 1.0, 0.0, true);

  scene.movers.get_mut(player_id(), 0).expect("a mover").steady_until = 100;
  knock_back(&mut scene, &[hit(HitKind::Wound, 8.0 * MASS)]);

  assert_eq!(find_fall(&scene), None);

  let launch: Vec3 = scene.movers.get(player_id()).expect("a mover").launch.expect("a shove");

  assert!(launch.length() <= Knockback::MOST_STEADY_SPEED + 1e-4, "{launch}");
}

#[test]
fn throws_one_that_is_down_again_once() {
  let mut scene: FallScene = scene(MovementMode::NavWalk, 1.0, 0.0, true);
  let blast: Hit = hit(HitKind::Explosion, 2.0 * MASS);

  knock_back(&mut scene, std::slice::from_ref(&blast));

  let once: f32 = find_fall(&scene).expect("it falls").x;

  knock_back(&mut scene, std::slice::from_ref(&blast));

  let twice: f32 = find_fall(&scene).expect("it falls").x;

  assert!(twice > once + 1.5, "{once} then {twice} m/s");
  knock_back(&mut scene, std::slice::from_ref(&blast));

  let thrice: f32 = find_fall(&scene).expect("it falls").x;

  assert!(
    thrice - twice <= 1.0 + 1e-3,
    "{twice} then {thrice} m/s, as any other hit pushes it"
  );
}

#[test]
fn only_nudges_one_that_is_down_by_the_hardest_hit_other_than_a_blast() {
  for kind in [HitKind::Wound, HitKind::FireWound] {
    let mut scene: FallScene = scene(MovementMode::NavWalk, 1.0, 0.0, true);

    knock_back(&mut scene, &[hit(HitKind::Explosion, 2.0 * MASS)]);

    let before: Vec3 = find_fall(&scene).expect("it falls");

    knock_back(&mut scene, &[hit(kind, 9.0 * MASS)]);

    let nudge: f32 = (find_fall(&scene).expect("it falls") - before).length();

    assert!(nudge > 0.0 && nudge <= 1.0 + 1e-3, "{nudge} m/s by {kind:?}");
  }
}

#[test]
fn moves_nobody_by_a_hit_that_pushes_nowhere_even_from_no_speed() {
  let crash: Hit = Hit {
    direction: Vec3::ZERO,
    ..hit(HitKind::Strike, 0.0)
  };
  let rule: KnockbackRule = KnockbackRule {
    push: HitPush::Blow(BlowPush {
      player_shove: 0.0,
      creature_shove: 0.0,
      knockdown: 0.0,
    }),
    stops_player: false,
  };

  for mode in [MovementMode::Walk, MovementMode::NavWalk] {
    let mut scene: FallScene = scene(mode, 1.0, 0.0, true);

    knock_back_by(&mut scene, std::slice::from_ref(&crash), &|_| rule);
    assert_eq!(scene.movers.get(player_id()).expect("a mover").launch, None, "{mode:?}");
    assert_eq!(find_fall(&scene), None, "{mode:?}");
  }
}

#[test]
fn drops_the_dead_as_what_killed_them_struck_and_those_nothing_struck_where_they_stand() {
  for (kind, speed) in [
    (HitKind::FireWound, 3.0),
    (HitKind::Wound, 3.0),
    (HitKind::Explosion, 0.5),
  ] {
    let mut struck: FallScene = scene(MovementMode::NavWalk, 0.0, 0.0, true);

    knock_back(&mut struck, &[hit(kind, 0.5 * MASS)]);

    let thrown: Vec3 = find_fall(&struck).expect("it falls") - GOING;

    assert!(
      (thrown - Vec3::X * speed).length() < 1e-3,
      "six times as hard but by a blast: {thrown} by {kind:?}"
    );
  }

  let mut starved: FallScene = scene(MovementMode::NavWalk, 0.0, 0.0, true);

  knock_back(&mut starved, &[]);
  assert_eq!(find_fall(&starved), Some(GOING));
}

#[test]
fn moves_each_body_from_the_speeds_of_the_rule_and_no_hit_kind_by_its_name() {
  let blow = |player_shove: f32, creature_shove: f32, knockdown: f32| {
    HitPush::Blow(BlowPush {
      player_shove,
      creature_shove,
      knockdown,
    })
  };
  let shot = |creature_shove: f32, knockdown: f32| {
    HitPush::Shot(ShotPush {
      creature_shove,
      knockdown,
    })
  };

  // Each hit gives 2 m/s, and a blast fells from the 1 m/s of the build.
  for (mode, push, is_shoved, is_down) in [
    (MovementMode::Walk, blow(1.9, 9.0, 9.0), true, false),
    (MovementMode::Walk, blow(2.1, 0.0, 9.0), false, false),
    (MovementMode::NavWalk, blow(9.0, 1.9, 9.0), true, false),
    (MovementMode::NavWalk, blow(0.0, 2.1, 9.0), false, false),
    (MovementMode::Walk, blow(9.0, 9.0, 1.9), false, true),
    (MovementMode::NavWalk, blow(9.0, 9.0, 1.9), false, true),
    (MovementMode::Walk, shot(0.0, 0.0), false, false),
    (MovementMode::NavWalk, shot(1.9, 9.0), true, false),
    (MovementMode::NavWalk, shot(2.1, 9.0), false, false),
    (MovementMode::NavWalk, shot(9.0, 1.9), false, true),
    (
      MovementMode::Walk,
      HitPush::Blast(BlastPush { shove: 9.0 }),
      false,
      true,
    ),
    (MovementMode::Walk, HitPush::None, false, false),
    (MovementMode::NavWalk, HitPush::None, false, false),
  ] {
    for kind in [HitKind::Explosion, HitKind::FireWound, HitKind::Wound] {
      let mut scene: FallScene = scene(mode, 1.0, 0.0, true);

      knock_back_by(&mut scene, &[hit(kind, 2.0 * MASS)], &|_| KnockbackRule {
        push,
        stops_player: false,
      });

      let is_launched: bool = scene.movers.get(player_id()).expect("a mover").launch.is_some();

      assert_eq!(
        (is_launched, find_fall(&scene).is_some()),
        (is_shoved, is_down),
        "{mode:?} by {push:?}"
      );
    }
  }
}

#[test]
fn hides_no_push_behind_a_harder_hit_that_pushes_nobody() {
  let hits: [Hit; 2] = [hit(HitKind::Telepatic, 9.0 * MASS), hit(HitKind::Wound, 2.0 * MASS)];

  assert_eq!(
    strike(MovementMode::Walk, 1.0, 0.0, &hits).launch,
    Some(thrown(2.0)),
    "the weaker hit shoves"
  );

  let mut killed: FallScene = scene(MovementMode::NavWalk, 0.0, 0.0, true);

  knock_back(&mut killed, &hits[..1]);
  assert_eq!(find_fall(&killed), Some(GOING), "the dead fall as they went");
}
