//! Objects that a new game creates from what its definitions place.

use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_game_alife::{AlifePart, AlifeScheduleRule, AlifeSwitching};
use xrf_game_graph::{LevelId, WorldGraph};
use xrf_game_objects::{
  EntityName, ObjectBox, ObjectCreature, ObjectId, ObjectPlace, ObjectRegistry, ObjectScheduleKind, ObjectSwitching,
  ObjectTrader, ObjectVisual, Placement, PlacementKey, Placements,
};
use xrf_math::glam::Vec3;

use crate::fixtures::definition_fixtures::{read_definitions, read_level_contents};
use crate::fixtures::fixture_states::graph_named;
use crate::fixtures::text_config_source::TextConfigSource;
use crate::spawn::entity::entity_definition::EntityDefinition;
use crate::spawn::entity::game_entities::GameEntities;
use crate::spawn::game_definitions::GameDefinitions;
use crate::spawn::game_world_start::GameWorldStart;
use crate::spawn::level::level_contents::LevelContents;

const DEFINITIONS: &str = "\
[item.bread]
type = consumable
weight = 1
cost = 1
visual = bread

[entity.bread]
item = bread

[creature.actor]
type = actor

[creature_inventory.actor]
max_weight = 50

[entity.actor]
creature = actor
inventory = actor

[creature.stalker]
type = stalker

[entity.stalker]
creature = stalker
alife.schedule = creature

[entity.safe]
is_inventory_box = true

[entity.space_restrictor]
alife.switching = always_online
";

const SYSTEM: &str = "\
[actor]
visual = hero

[stalker]
visual = novice
character_profile = sim_default_stalker_0
";

fn visual(name: &str) -> ObjectVisual {
  ObjectVisual::of_name(name).expect("a model")
}

/// Starts a new game with what `placements` places, one block of fields under each name on the level.
fn start(placements: &[(&str, &str)], system: &str) -> XrfResult<GameWorldStart> {
  let placements: String = placements
    .iter()
    .map(|(name, fields)| format!("[placement.zaton.{name}]\nposition = 0, 0, 0\n{fields}\n\n"))
    .collect();
  let definitions: GameDefinitions = read_definitions(&format!("{DEFINITIONS}\n{placements}"));

  GameWorldStart::place(
    graph_named("zaton", "jupiter"),
    BTreeMap::new(),
    &definitions,
    &TextConfigSource::new(system, &[]),
    None,
  )
}

#[test]
fn creates_each_object_as_its_entity_says_changed_by_its_placement() {
  let GameWorldStart { objects, player, .. } = start(
    &[
      ("actor", "entity = actor\ncharacter.profile = hero"),
      ("bread_new", "entity = bread"),
      ("bread_old", "entity = bread\nvisual = mouldy\nitem.condition = 0.5"),
      (
        "noah",
        "entity = stalker\nvisual = noah\ncharacter = { id = zat_noah, rank = 300, reputation = -20 }",
      ),
      ("novice", "entity = stalker"),
      ("safe", "entity = safe"),
      ("yard", "entity = space_restrictor"),
      ("yard_closed", "entity = space_restrictor\nswitching = always_offline"),
    ],
    SYSTEM,
  )
  .expect("the game starts");
  let [actor, new, old, noah, novice, safe, yard, closed_yard]: [ObjectId; 8] =
    [0, 1, 2, 3, 4, 5, 6, 7].map(ObjectId::of_index);

  assert_eq!(player, actor);
  assert_eq!(
    [new, old, noah, safe].map(|id| objects.get_items().get(id).map(|item| item.condition)),
    [Some(1.0), Some(0.5), None, None]
  );
  assert_eq!(
    [actor, new, old, noah, novice, safe].map(|id| objects.get_visuals().get(id).cloned()),
    [
      Some(visual("hero")),
      Some(visual("bread")),
      Some(visual("mouldy")),
      Some(visual("noah")),
      Some(visual("novice")),
      None
    ]
  );
  assert_eq!(
    [actor, noah, novice, safe].map(|id| objects.get_creatures().get(id).copied()),
    [
      Some(ObjectCreature { health: 1.0 }),
      Some(ObjectCreature { health: 1.0 }),
      Some(ObjectCreature { health: 1.0 }),
      None
    ]
  );

  let picked: ObjectTrader = ObjectTrader {
    profile: String::from("sim_default_stalker_0"),
    character: None,
    rank: None,
    reputation: None,
    is_infinite_ammo: true,
  };

  assert_eq!(objects.get_traders().get(novice), Some(&picked));
  assert_eq!(
    objects.get_traders().get(noah),
    Some(&ObjectTrader {
      character: Some(String::from("zat_noah")),
      rank: Some(300),
      reputation: Some(-20),
      ..picked.clone()
    })
  );
  assert_eq!(
    objects.get_traders().get(actor),
    Some(&ObjectTrader {
      profile: String::from("hero"),
      is_infinite_ammo: false,
      ..picked
    })
  );
  assert_eq!(
    objects.get_schedules().get(noah).map(|schedule| schedule.kind),
    Some(ObjectScheduleKind::Creature)
  );
  assert_eq!(objects.get_boxes().get(safe), Some(&ObjectBox::default()));
  assert_eq!(
    [safe, yard, closed_yard].map(|id| objects.get_records().get(id).map(|record| record.switching)),
    [
      Some(ObjectSwitching::ByDistance),
      Some(ObjectSwitching::AlwaysOnline),
      Some(ObjectSwitching::AlwaysOffline)
    ],
    "as the entity says, unless the placement chooses"
  );
}

#[test]
fn completes_what_play_makes_by_its_entity_and_leaves_what_was_placed() {
  let entities: GameEntities = GameEntities::new([(
    EntityName::new("squad"),
    EntityDefinition {
      alife: AlifePart {
        switching: AlifeSwitching::Group,
        schedule: Some(AlifeScheduleRule::Group),
      },
      ..EntityDefinition::default()
    },
  )]);
  let mut placements: Placements = Placements::default();

  placements
    .add(Placement {
      key: PlacementKey::new(Some("zaton"), "placed").expect("a key"),
      level: LevelId::new(0, "zaton"),
      story_id: None,
      entity: EntityName::new("squad"),
      name: String::from("placed"),
      position: Vec3::ZERO,
      direction: Vec3::ZERO,
      game_vertex: None,
      switching: Some(ObjectSwitching::AlwaysOnline),
      custom_data: None,
    })
    .expect("a key of its own");

  let mut objects: ObjectRegistry = ObjectRegistry::of_placements(&placements);
  let placed: ObjectId = ObjectId::of_index(0);
  let place: ObjectPlace = objects.get_place(placed).expect("the place of an object");
  let [squad, plain]: [ObjectId; 2] = ["squad", "bread"].map(|entity| {
    objects
      .create_in_play(&EntityName::new(entity), place)
      .expect("a free id")
  });

  entities.fill_made(&mut objects, &[placed, squad, plain]);

  assert_eq!(
    [placed, squad, plain].map(|id| {
      (
        objects.get_records().get(id).map(|record| record.switching),
        objects.get_schedules().get(id).map(|schedule| schedule.kind),
      )
    }),
    [
      (Some(ObjectSwitching::AlwaysOnline), None),
      (Some(ObjectSwitching::Group), Some(ObjectScheduleKind::Group)),
      (Some(ObjectSwitching::ByDistance), None),
    ]
  );
}

#[test]
fn refuses_to_start_without_one_actor_and_the_section_of_each_creature() {
  let actor: &str = "entity = actor";

  for (placements, system, refusal) in [
    (
      &[][..],
      SYSTEM,
      "the definitions place no actor on a level of the world, so the game has none to start on",
    ),
    (
      &[("second", actor), ("first", actor)][..],
      SYSTEM,
      "the definitions place two actors, 'first' and 'second', so the player is not known",
    ),
    (
      &[("actor", actor)][..],
      "",
      "[placement.zaton.actor] is refused: system.ltx has no section of its creature 'actor'",
    ),
  ] {
    let error: String = start(placements, system).err().expect("refused").to_string();

    assert!(error.contains(refusal), "{error}");
  }
}

/// Starts a game on `level` in a world of two levels, each with stairs of its own, and the actor on the first.
fn start_with_stairs(level: Option<&str>) -> XrfResult<GameWorldStart> {
  let definitions: GameDefinitions = read_definitions(&format!(
    "{DEFINITIONS}\n[entity.stairs]\n\n[placement.zaton.actor]\nentity = actor\nposition = 0, 0, 0\n"
  ));
  let graph: WorldGraph = graph_named("zaton", "jupiter");
  let contents: BTreeMap<LevelId, LevelContents> = graph
    .get_levels()
    .iter()
    .map(|level| {
      let text: String = format!(
        "[placement.{}.stairs]\nentity = stairs\nposition = 0, 0, 0\nladder.size = 1, 4, 0.5\n",
        level.name
      );
      let (contents, issues): (LevelContents, Vec<String>) = read_level_contents(&text, &level.name, &definitions);

      assert!(issues.is_empty(), "{issues:?}");

      (level.id, contents)
    })
    .collect();

  GameWorldStart::place(
    graph,
    contents,
    &definitions,
    &TextConfigSource::new(SYSTEM, &[]),
    level,
  )
}

#[test]
fn places_the_objects_of_the_opened_level_alone_after_those_of_the_world() {
  for (level, opened, closed) in [(None, "zaton", "jupiter"), (Some("jupiter"), "jupiter", "zaton")] {
    let GameWorldStart {
      objects,
      level_placed,
      level,
      ..
    } = start_with_stairs(level).expect("starts");
    let stairs: ObjectId = objects.find_by_placement(&format!("{opened}.stairs")).expect("placed");

    assert_eq!(level.name, opened);
    assert_eq!(stairs, ObjectId::of_index(1));
    assert!(
      objects
        .get_records()
        .get(stairs)
        .is_some_and(|record| record.is_level_scoped)
    );
    assert_eq!(objects.find_by_placement(&format!("{closed}.stairs")), None);
    assert_eq!(level_placed.placements.len(), 1);
  }
}

#[test]
fn refuses_to_open_on_a_level_the_world_lacks() {
  let refusal: String = start_with_stairs(Some("pripyat"))
    .err()
    .expect("no such level")
    .to_string();

  assert!(
    refusal.contains("the world has no level 'pripyat' for the game to open on"),
    "{refusal}"
  );
}
