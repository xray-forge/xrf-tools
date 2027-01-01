use xrf_game_graph::GraphVertexId;
use xrf_game_objects::{EntityName, ObjectCreature, ObjectId, ObjectRecord, ObjectSwitching};
use xrf_math::glam::Vec3;

use crate::patrol::patrol_error::PatrolError;
use crate::patrol::patrol_route_type::PatrolRouteType;
use crate::tests::fixtures::{LEVEL, World, create, create_squad};

fn create_knife(world: &mut World) -> ObjectId {
  let id: ObjectId = world
    .objects
    .create(
      ObjectRecord {
        entity: EntityName::new("wpn_knife"),
        name: String::from("knife"),
        position: Vec3::ZERO,
        direction: Vec3::ZERO,
        game_vertex: Some(GraphVertexId::of_index(0)),
        placement: None,
        story_id: None,
        switching: ObjectSwitching::ByDistance,
        is_level_scoped: false,
      },
      Some(*LEVEL),
    )
    .expect("an id");

  world.objects.bring_online(id, 0);

  id
}

#[test]
fn refuses_each_follow_or_stop_it_cannot_take_in_one_line_changing_nothing() {
  let mut world: World = World::new();
  let stalker: ObjectId = create(&mut world.objects, "stalker", Vec3::ZERO, *LEVEL);
  let squad: ObjectId = create(&mut world.objects, "squad", Vec3::ZERO, *LEVEL);
  let knife: ObjectId = create_knife(&mut world);
  let offline: ObjectId = create(&mut world.objects, "stalker", Vec3::ZERO, *LEVEL);
  let dead: ObjectId = create(&mut world.objects, "stalker", Vec3::ZERO, *LEVEL);
  let held: ObjectId = create(&mut world.objects, "stalker", Vec3::ZERO, *LEVEL);
  let ghost: ObjectId = create(&mut world.objects, "ghost", Vec3::ZERO, *LEVEL);
  let player: ObjectId = world.player;
  let nobody: ObjectId = ObjectId::of_index(999);
  let led_offline: ObjectId = create_squad(&mut world.objects, &[offline, stalker]);

  assert!(world.objects.form_group(squad, None));
  world.objects.take_offline(offline);
  world.objects.set_creature(dead, ObjectCreature { health: 0.0 });
  assert!(world.objects.transfer(held, Some(stalker), 0));
  world.apply_deferred();

  let raw = |id: ObjectId| id.get_raw();
  let refusals: Vec<(ObjectId, &str, PatrolError)> = vec![
    (nobody, "loop", PatrolError::ObjectNotFound { object: raw(nobody) }),
    (player, "loop", PatrolError::Player { object: raw(player) }),
    (squad, "loop", PatrolError::EmptySquad { object: raw(squad) }),
    (knife, "loop", PatrolError::NotCreature { object: raw(knife) }),
    (offline, "loop", PatrolError::Offline { object: raw(offline) }),
    (led_offline, "loop", PatrolError::Offline { object: raw(offline) }),
    (dead, "loop", PatrolError::Dead { object: raw(dead) }),
    (
      held,
      "loop",
      PatrolError::Held {
        object: raw(held),
        holder: raw(stalker),
      },
    ),
    (
      ghost,
      "loop",
      PatrolError::NoSpeed {
        object: raw(ghost),
        entity: EntityName::new("ghost"),
      },
    ),
    (
      stalker,
      "nowhere",
      PatrolError::PatrolNotFound {
        patrol: String::from("nowhere"),
      },
    ),
    (
      stalker,
      "empty",
      PatrolError::PatrolEmpty {
        patrol: String::from("empty"),
      },
    ),
  ];

  for (object, patrol, error) in refusals {
    let line: String = error.to_string();

    assert_eq!(
      world.follow(object, patrol, PatrolRouteType::Continue),
      Err(error),
      "{object} {patrol}"
    );
    assert!(!line.is_empty() && !line.contains('\n'), "{line}");
  }

  for object in [stalker, squad] {
    assert_eq!(world.stop(object), Ok(()), "it walks none already");
  }

  assert_eq!(world.stop(knife), Err(PatrolError::NotCreature { object: raw(knife) }));

  assert!(world.stores.routes.is_empty());
  assert!(world.stores.slots.is_empty());
  assert!(world.stores.paths.is_empty());
}

#[test]
fn says_why_in_the_words_a_console_shows() {
  assert_eq!(
    PatrolError::EmptySquad { object: 4 }.to_string(),
    "object 4 is a squad with no members"
  );
  assert_eq!(
    PatrolError::NoSpeed {
      object: 7,
      entity: EntityName::new("ghost"),
    }
    .to_string(),
    "object 7's entity [ghost] gives no walking speed"
  );
  assert_eq!(
    PatrolError::PatrolNotFound {
      patrol: String::from("far"),
    }
    .to_string(),
    "the level has no patrol 'far'"
  );
}
