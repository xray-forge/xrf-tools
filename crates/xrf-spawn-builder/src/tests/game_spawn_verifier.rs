use uuid::uuid;
use xrf_error::XrfResult;
use xrf_spawn::{AlifeObject, AlifeObjectInherited, SpawnFile};

use crate::tests::game_spawn::{build, levels};
use crate::{GameSpawnDifference, GameSpawnVerifier};

/// A spawn of two levels, and what the verifier says of it once `change` has edited it.
fn verify(change: impl Fn(&mut SpawnFile)) -> XrfResult<Vec<String>> {
  let (a, b) = levels()?;
  let reference: SpawnFile = build(&a, &b, None)?;
  let mut spawn: SpawnFile = reference.clone();

  change(&mut spawn);

  Ok(
    GameSpawnVerifier::verify(&spawn, &reference)
      .iter()
      .map(GameSpawnDifference::to_string)
      .collect(),
  )
}

fn with_custom_data(spawn: &mut SpawnFile, text: &str) {
  for object in &mut spawn.alife_spawn.objects {
    if let AlifeObjectInherited::SeLevelChanger(changer) = &mut object.inherited {
      changer.base.base.custom_data = text.to_owned();
    }
  }
}

#[test]
fn takes_what_a_build_leaves_to_chance_for_the_same() -> XrfResult {
  assert_eq!(
    verify(|spawn| {
      spawn.header.guid = uuid!("cccccccc-cccc-cccc-cccc-cccccccccccc");
      spawn.alife_spawn.objects.reverse();
      spawn.patrols.patrols.reverse();

      for object in &mut spawn.alife_spawn.objects {
        object.header.spawn_id = 7;
        object.header.position.x += 0.0001;
        object.header.direction.y += std::f32::consts::TAU;

        if let AlifeObjectInherited::SeActor(actor) = &mut object.inherited {
          actor.base.update_weapon = !actor.base.update_weapon;
        }
      }

      for edge in &mut spawn.graphs.edges {
        edge.distance *= 1.005;
      }

      for point in spawn.patrols.patrols.iter_mut().flat_map(|patrol| &mut patrol.points) {
        if point.level_vertex_id == u32::MAX {
          point.game_vertex_id = 0;
        }
      }
    })?,
    [""; 0]
  );

  Ok(())
}

#[test]
fn lets_an_entity_stand_where_its_level_held_its_placement_otherwise() -> XrfResult {
  let (a, b) = levels()?;
  let reference: SpawnFile = build(&a, &b, None)?;
  let mut spawn: SpawnFile = reference.clone();
  let entity: &mut AlifeObject = spawn
    .alife_spawn
    .objects
    .iter_mut()
    .find(|entity| entity.inherited.get_abstract().is_some())
    .expect("an entity on a game vertex");

  entity.header.position.x += 1.0;
  entity.header.direction.y += 0.5;

  let name: String = entity.header.name.clone();
  let vertex: u16 = entity.inherited.get_abstract().map_or(0, |it| it.game_vertex_id);
  let level_id: u8 = spawn.graphs.vertices[usize::from(vertex)].level_id;
  let level: String = spawn
    .graphs
    .levels
    .iter()
    .find(|level| level.id == level_id)
    .map(|level| level.name.clone())
    .expect("the entity's level");
  let verify = |placed_level: &str| {
    GameSpawnVerifier::verify_opt(&spawn, &reference, |level, entity| {
      level == placed_level && entity == name
    })
  };

  assert_eq!(verify(&level), Vec::<GameSpawnDifference>::new());

  // Held on another level, its placement is no other's.
  let differences: Vec<GameSpawnDifference> = verify("another");

  assert_eq!(differences.len(), 1, "{differences:?}");
  assert!(
    differences[0].to_string().ends_with("its direction.y is another"),
    "{}",
    differences[0]
  );

  Ok(())
}

#[test]
fn names_what_differs_by_its_part_and_the_first_of_it() -> XrfResult {
  assert_eq!(
    verify(|spawn| {
      spawn.graphs.vertices[1].level_vertex_id += 1;
      spawn.graphs.edges[0].distance *= 1.5;
      spawn.alife_spawn.objects.remove(0);
      spawn.patrols.patrols[0].points[0].position.x += 1.0;
      spawn.patrols.patrols[1].name = String::from("another");
      with_custom_data(spawn, "[logic]");
    })?
    .iter()
    .map(|difference| difference
      .split(" differ, such as ")
      .next()
      .unwrap_or_default()
      .to_owned())
    .collect::<Vec<_>>(),
    ["1 graph vertices", "1 graph edges", "3 entities", "3 patrols"]
  );

  let named: Vec<String> = verify(|spawn| with_custom_data(spawn, "[logic]"))?;

  assert_eq!(named.len(), 1);
  assert!(named[0].ends_with("customData is another"), "{}", named[0]);

  Ok(())
}
