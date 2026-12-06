use xrf_game_loop::LoopOutcome;
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectRecord, ObjectSwitching};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::patrol::patrol_command::PatrolCommand;
use crate::patrol::patrol_error::PatrolError;
use crate::patrol::patrol_route_type::PatrolRouteType;
use crate::tests::fixtures::{LEVEL, OTHER_LEVEL, World, create, create_squad};

/// Creates an online knife, no creature, at the origin of the test level.
fn create_knife(world: &mut World) -> ObjectId {
  let id: ObjectId = world
    .objects
    .create(
      ObjectRecord {
        section: String::from("wpn_knife"),
        name: String::from("knife"),
        class: ClsId::WpKnife,
        position: Vec3::ZERO,
        direction: Vec3::ZERO,
        game_vertex: Some(0),
        level_vertex: Some(0),
        story_id: None,
        spawn_id: ObjectRecord::NO_SPAWN_ID,
        switching: ObjectSwitching::ByDistance,
      },
      Some(LEVEL),
    )
    .expect("an id");

  world.objects.bring_online(id, 0);

  id
}

fn follow(object: u64, patrol: &str) -> PatrolCommand {
  PatrolCommand::Follow {
    object,
    patrol: String::from(patrol),
    route_type: PatrolRouteType::Continue,
  }
}

#[test]
fn refuses_each_follow_or_stop_it_cannot_take_in_one_line_changing_nothing() {
  let mut world: World = World::new();
  let stalker: ObjectId = create(&mut world.objects, "stalker", ClsId::AiStlS, Vec3::ZERO, LEVEL);
  let squad: ObjectId = create(&mut world.objects, "squad", ClsId::OnOffS, Vec3::ZERO, LEVEL);
  let knife: ObjectId = create_knife(&mut world);
  let offline: ObjectId = create(&mut world.objects, "stalker", ClsId::AiStlS, Vec3::ZERO, LEVEL);
  let dead: ObjectId = create(&mut world.objects, "stalker", ClsId::AiStlS, Vec3::ZERO, LEVEL);
  let held: ObjectId = create(&mut world.objects, "stalker", ClsId::AiStlS, Vec3::ZERO, LEVEL);
  let ghost: ObjectId = create(&mut world.objects, "ghost", ClsId::AiStlS, Vec3::ZERO, LEVEL);
  let away: ObjectId = create(&mut world.objects, "stalker", ClsId::AiStlS, Vec3::ZERO, OTHER_LEVEL);
  let player: u64 = world.player.get_raw();
  // A squad whose commander is refused is refused for it, naming the commander.
  let led_offline: ObjectId = create_squad(&mut world.objects, &[offline, stalker]);

  assert!(world.objects.form_group(squad, None));
  world.objects.take_offline(offline);
  world.objects.set_creature(dead, ObjectCreature { health: 0.0 });
  assert!(world.objects.set_parent(held, Some(stalker)));
  world.apply_deferred();

  let raw = |id: ObjectId| id.get_raw();
  let refusals: Vec<(PatrolCommand, PatrolError)> = vec![
    (follow(999, "loop"), PatrolError::ObjectNotFound { object: 999 }),
    (
      follow(u64::MAX, "loop"),
      PatrolError::ObjectNotFound { object: u64::MAX },
    ),
    (follow(player, "loop"), PatrolError::Player { object: player }),
    (
      follow(raw(squad), "loop"),
      PatrolError::EmptySquad { object: raw(squad) },
    ),
    (
      follow(raw(knife), "loop"),
      PatrolError::NotCreature { object: raw(knife) },
    ),
    (
      follow(raw(offline), "loop"),
      PatrolError::Offline { object: raw(offline) },
    ),
    (
      follow(raw(led_offline), "loop"),
      PatrolError::Offline { object: raw(offline) },
    ),
    (follow(raw(dead), "loop"), PatrolError::Dead { object: raw(dead) }),
    (
      follow(raw(held), "loop"),
      PatrolError::Held {
        object: raw(held),
        holder: raw(stalker),
      },
    ),
    (
      follow(raw(ghost), "loop"),
      PatrolError::NoSpeed {
        object: raw(ghost),
        section: String::from("ghost"),
      },
    ),
    (
      follow(raw(stalker), "nowhere"),
      PatrolError::PatrolNotFound {
        patrol: String::from("nowhere"),
      },
    ),
    (
      follow(raw(stalker), "empty"),
      PatrolError::PatrolEmpty {
        patrol: String::from("empty"),
      },
    ),
    (
      follow(raw(stalker), "far"),
      PatrolError::OtherLevel {
        object: raw(stalker),
        patrol: String::from("far"),
      },
    ),
    (
      follow(raw(away), "loop"),
      PatrolError::OtherLevel {
        object: raw(away),
        patrol: String::from("loop"),
      },
    ),
    (
      PatrolCommand::Stop { object: raw(stalker) },
      PatrolError::NotFollowing { object: raw(stalker) },
    ),
    (
      PatrolCommand::Stop { object: raw(squad) },
      PatrolError::NotFollowing { object: raw(squad) },
    ),
  ];

  for (command, error) in refusals {
    let line: String = error.to_string();

    assert_eq!(world.apply(command.clone()), LoopOutcome::Refused(error), "{command:?}");
    assert!(!line.is_empty() && !line.contains('\n'), "{line}");
  }

  assert!(world.patrol_routes.get_routes().is_empty());
  assert!(world.formation_slots.get_slots().is_empty());
  assert!(world.navigation.get_requests().is_empty() && world.navigation.get_statuses().is_empty());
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
      section: String::from("ghost"),
    }
    .to_string(),
    "object 7's section [ghost] gives no walking speed"
  );
  assert_eq!(
    PatrolError::OtherLevel {
      object: 7,
      patrol: String::from("far"),
    }
    .to_string(),
    "patrol 'far' is not on object 7's level"
  );
}
