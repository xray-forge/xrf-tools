//! Damage types that bullets and hard landings hit with, each named by the definition of what deals them.

use std::sync::Arc;

use xrf_game_ballistics::{BulletHit, BulletHitOutcome, BulletSource, BulletTarget};
use xrf_game_contract::{DamageTypes, Hit};
use xrf_game_movement::MovementCrash;
use xrf_game_objects::{EntityName, ObjectId};
use xrf_math::glam::Vec3;

use crate::fixtures::combat_fixtures::{add_shooter, armed_state};
use crate::fixtures::definition_fixtures::read_definitions;
use crate::fixtures::fixture_states::{player_id, static_data_mut};
use crate::spawn::game_definitions::GameDefinitions;
use crate::state::game_state::GameState;
use crate::state::game_static_data::GameStaticData;

/// Returns the name of the damage type of `hit`.
fn name_of(game: &GameState, hit: Option<Hit>) -> Option<String> {
  let names: &DamageTypes = game.static_data.damage_types.get_names();

  names.get_name(hit?.damage_type).map(String::from)
}

#[test]
fn a_bullet_hits_with_the_type_of_its_round_or_explosion_and_one_without_a_type_hits_nobody() {
  let mut game: GameState = armed_state();
  let definitions: GameDefinitions = read_definitions(
    "[damage_type.shard]\norder = 1\narmor = none\npush.rule = none\n[entity.bomb]\nexplosion = bomb\n\
     [explosion.bomb.fragments]\ncount = 1\nspeed = 1\nrange = 1\npower = 1\ndamage_type = shard\n",
  );

  static_data_mut(&mut game).explosions = Arc::clone(&definitions.explosions);

  let body: Option<BulletTarget> = Some(BulletTarget {
    object: player_id(),
    bone: 0,
  });
  let hit = |game: &GameState, source: BulletSource, target: Option<BulletTarget>| -> Option<String> {
    let hit: Option<Hit> = game.find_creature_hit(&BulletHit {
      source,
      owner: player_id(),
      target,
      point: Vec3::ZERO,
      direction: Vec3::Z,
      normal: Vec3::NEG_Z,
      material: 0,
      power: 0.5,
      impulse: 1.0,
      armor_piercing: 0.0,
      outcome: BulletHitOutcome::Stuck,
    });

    name_of(game, hit)
  };
  let bullet = |ammo: &str, target: Option<BulletTarget>| -> Option<String> {
    let source: BulletSource = BulletSource::Round {
      weapon: ObjectId::of_index(5),
      ammo: EntityName::new(ammo),
    };

    hit(&game, source, target)
  };
  let fragment = |game: &GameState, entity: &str| -> Option<String> {
    let source: BulletSource = BulletSource::Fragment {
      entity: EntityName::new(entity),
    };

    hit(game, source, body)
  };

  assert_eq!(bullet("ammo_5.45x39_fmj", body).as_deref(), Some("bullet"));
  assert_eq!(bullet("ammo_5.45x39_fmj", None), None, "a level face");
  assert_eq!(bullet("pebble", body), None, "no round is defined of it");
  assert_eq!(fragment(&game, "bomb"), None, "the game has no such type");
  assert_eq!(fragment(&game, "pebble"), None, "it does not explode");

  static_data_mut(&mut game).damage_types = Arc::clone(&definitions.damage_types);

  assert_eq!(fragment(&game, "bomb").as_deref(), Some("shard"));
}

#[test]
fn a_hard_landing_hits_with_the_types_of_the_body_under_any_name() {
  let mut game: GameState = armed_state();
  let shooter: ObjectId = add_shooter(&mut game);
  let definitions: GameDefinitions = read_definitions(
    "[damage_type.my_mod.slam]\norder = 1\narmor = none\npush.rule = none\n\
     [damage_type.my_mod.glow]\norder = 2\narmor = none\npush.rule = none\n\
     [entity.stalker]\ncreature = stalker\n[creature.stalker]\ntype = stalker\nbody = stalker\n\
     [creature_body.stalker]\nheight = 1.8\nradius = 0.35\nmass = 80\n\
     crash_damage_type = my_mod.slam\ninjurious_crash_damage_type = my_mod.glow\n",
  );
  let data: &mut GameStaticData = static_data_mut(&mut game);

  data.damage_types = Arc::clone(&definitions.damage_types);
  data.creature_shapes = Arc::clone(&definitions.creatures.shapes);

  let land = |mover: ObjectId, is_injurious: bool| -> Option<String> {
    let crash: MovementCrash = MovementCrash {
      power: 0.3,
      speed: 15.0,
      is_injurious,
    };

    name_of(&game, game.find_crash_hit(mover, crash))
  };

  assert_eq!(land(shooter, false).as_deref(), Some("my_mod.slam"));
  assert_eq!(land(shooter, true).as_deref(), Some("my_mod.glow"));
  assert_eq!(land(player_id(), false), None, "its entity has no body");
}
