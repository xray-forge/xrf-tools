//! Objects that a new game creates from the placements and their parts.

use std::sync::Arc;

use uuid::Uuid;
use xrf_collections::HashMap;
use xrf_game_alife::{AlifePart, AlifeScheduleRule, AlifeSwitching};
use xrf_game_contract::{CreatureType, CreatureTypes, ItemType};
use xrf_game_graph::{GamePatrols, WorldGraph};
use xrf_game_inventory::{ItemDefinition, ItemDefinitions, ItemPart};
use xrf_game_objects::{
  EntityName, ObjectBox, ObjectCreature, ObjectId, ObjectPlace, ObjectRegistry, ObjectSchedule, ObjectScheduleKind,
  ObjectSwitching, ObjectTrader, ObjectVisual, Placement, PlacementKey, Placements,
};
use xrf_math::glam::Vec3;

use crate::spawn::entity::entity_definition::EntityDefinition;
use crate::spawn::entity::game_entities::GameEntities;
use crate::spawn::game_creatures::GameCreatures;
use crate::spawn::game_definitions::GameDefinitions;
use crate::spawn::game_spawn::GameSpawn;
use crate::spawn::game_spawn_start::GameSpawnStart;
use crate::spawn::placement_parts::PlacementParts;

fn key(name: &str) -> PlacementKey {
  PlacementKey::new(None, name).expect("a key")
}

fn visual(name: &str) -> ObjectVisual {
  ObjectVisual::of_name(name).expect("a model")
}

/// Creates the placement `name` of `entity` off the graph.
fn placement(name: &str, entity: &str) -> Placement {
  Placement {
    key: key(name),
    level: None,
    story_id: None,
    holder: None,
    entity: EntityName::new(entity),
    name: String::from(name),
    position: Vec3::ZERO,
    direction: Vec3::ZERO,
    game_vertex: None,
    switching: None,
    custom_data: None,
  }
}

#[test]
fn creates_items_and_entities_from_their_definitions_and_every_other_row_from_the_parts() {
  let mut placements: Placements = Placements::default();
  let creature: ObjectCreature = ObjectCreature { health: 0.5 };
  let schedule: ObjectSchedule = ObjectSchedule {
    kind: ObjectScheduleKind::Creature,
    direct_control: true,
    updated: None,
  };
  let trader: ObjectTrader = ObjectTrader {
    profile: String::from("sim_default_stalker_0"),
    character: None,
    rank: Some(300),
    reputation: None,
    is_infinite_ammo: true,
  };
  let inventory_box: ObjectBox = ObjectBox {
    can_take: false,
    is_closed: true,
  };

  for placed in [
    placement("bread_new", "bread"),
    placement("bread_old", "bread"),
    placement("noah", "stalker"),
    placement("safe", "inventory_box"),
    placement("yard", "space_restrictor"),
    Placement {
      switching: Some(ObjectSwitching::AlwaysOffline),
      ..placement("yard_closed", "space_restrictor")
    },
  ] {
    placements.add(placed).expect("a key of its own");
  }

  let spawn: GameSpawn = GameSpawn {
    guid: Uuid::nil(),
    placements,
    parts: PlacementParts {
      visuals: HashMap::from_iter([(key("bread_old"), visual("mouldy")), (key("noah"), visual("noah"))]),
      items: HashMap::from_iter([(
        key("bread_old"),
        ItemPart {
          condition: Some(0.5),
          ..ItemPart::default()
        },
      )]),
      boxes: HashMap::from_iter([(key("safe"), inventory_box)]),
      creatures: HashMap::from_iter([(key("noah"), creature)]),
      traders: HashMap::from_iter([(key("noah"), trader.clone())]),
      ..PlacementParts::default()
    },
    graph: WorldGraph::default(),
    patrols: GamePatrols::default(),
  };
  let items: ItemDefinitions = ItemDefinitions::new([(
    EntityName::new("bread"),
    ItemDefinition {
      visual: Some(String::from("bread")),
      ..ItemDefinition::new(ItemType::Consumable)
    },
  )]);

  let entities: GameEntities = GameEntities::new(
    [
      (
        "stalker",
        AlifePart {
          switching: AlifeSwitching::ByDistance,
          schedule: Some(AlifeScheduleRule::Creature),
        },
      ),
      (
        "space_restrictor",
        AlifePart {
          switching: AlifeSwitching::AlwaysOnline,
          schedule: None,
        },
      ),
    ]
    .map(|(entity, alife)| {
      (
        EntityName::new(entity),
        EntityDefinition {
          alife,
          ..EntityDefinition::default()
        },
      )
    }),
  );
  let definitions: GameDefinitions = GameDefinitions {
    items: Arc::new(items),
    entities: Arc::new(entities),
    ..GameDefinitions::default()
  };
  let objects: ObjectRegistry = spawn.create_objects(&definitions);
  let [new, old, noah, safe, yard, closed_yard]: [ObjectId; 6] = [0, 1, 2, 3, 4, 5].map(ObjectId::of_index);

  assert_eq!(
    [new, old, noah, safe].map(|id| objects.get_items().get(id).map(|item| item.condition)),
    [Some(1.0), Some(0.5), None, None]
  );
  assert_eq!(
    [new, old, noah, safe].map(|id| objects.get_visuals().get(id).cloned()),
    [
      Some(visual("bread")),
      Some(visual("mouldy")),
      Some(visual("noah")),
      None
    ]
  );
  assert_eq!(objects.get_creatures().get(noah), Some(&creature));
  assert_eq!(objects.get_traders().get(noah), Some(&trader));
  assert_eq!(objects.get_schedules().get(noah), Some(&schedule));
  assert_eq!(objects.get_boxes().get(safe), Some(&inventory_box));
  assert_eq!(
    [safe, yard, closed_yard].map(|id| objects.get_records().get(id).map(|record| record.switching)),
    [
      Some(ObjectSwitching::ByDistance),
      Some(ObjectSwitching::AlwaysOnline),
      Some(ObjectSwitching::AlwaysOffline)
    ],
    "as the entity says, unless the placement chooses"
  );
  assert_eq!(
    spawn.describe_undeclared(&definitions).as_deref(),
    Some(
      "3 placements name an entity that nothing declares, so their objects do nothing; the first is 'bread_new' of \
       'bread'"
    )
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
      switching: Some(ObjectSwitching::AlwaysOnline),
      ..placement("placed", "squad")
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
fn refuses_to_start_on_a_spawn_that_does_not_hold_one_actor() {
  let definitions: GameDefinitions = GameDefinitions {
    creatures: GameCreatures {
      types: Arc::new(CreatureTypes::new([(EntityName::new("actor"), CreatureType::Actor)])),
      ..GameCreatures::default()
    },
    ..GameDefinitions::default()
  };

  for (names, refusal) in [
    (&[][..], "spawn 'camp' holds no actor"),
    (
      &["second", "first"][..],
      "spawn 'camp' holds two actors, 'first' and 'second', so the player is not known",
    ),
  ] {
    let mut placements: Placements = Placements::default();
    let mut creatures: HashMap<PlacementKey, ObjectCreature> = HashMap::default();

    for name in names {
      placements.add(placement(name, "actor")).expect("a key of its own");
      creatures.insert(key(name), ObjectCreature { health: 1.0 });
    }

    let spawn: GameSpawn = GameSpawn {
      guid: Uuid::nil(),
      placements,
      parts: PlacementParts {
        creatures,
        ..PlacementParts::default()
      },
      graph: WorldGraph::default(),
      patrols: GamePatrols::default(),
    };
    let error: String = GameSpawnStart::of_spawn("camp", spawn, &definitions, false)
      .err()
      .expect("refused")
      .to_string();

    assert!(error.contains(refusal), "{error}");
  }
}
