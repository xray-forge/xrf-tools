//! Objects that a new game creates from the placements and their parts.

use uuid::Uuid;
use xray_spawn::ClsId;
use xrf_collections::HashMap;
use xrf_game_contract::ItemType;
use xrf_game_graph::{GamePatrols, WorldGraph};
use xrf_game_inventory::{ItemDefinition, ItemDefinitions, ItemPart};
use xrf_game_objects::{
  ObjectBox, ObjectCreature, ObjectId, ObjectRegistry, ObjectSchedule, ObjectScheduleKind, ObjectSwitching,
  ObjectTrader, ObjectVisual, Placement, PlacementKey, Placements,
};
use xrf_math::glam::Vec3;

use crate::spawn::game_spawn::GameSpawn;
use crate::spawn::placement_parts::PlacementParts;

fn key(name: &str) -> PlacementKey {
  PlacementKey::new(None, name).expect("a key")
}

fn visual(name: &str) -> ObjectVisual {
  ObjectVisual::of_name(name).expect("a model")
}

/// Creates the placement `name` of `section` off the graph.
fn placement(name: &str, section: &str, class: ClsId) -> Placement {
  Placement {
    key: key(name),
    level: None,
    story_id: None,
    holder: None,
    section: String::from(section),
    name: String::from(name),
    class,
    position: Vec3::ZERO,
    direction: Vec3::ZERO,
    game_vertex: None,
    switching: ObjectSwitching::ByDistance,
    custom_data: None,
  }
}

#[test]
fn creates_items_from_their_definitions_and_every_other_row_from_the_parts() {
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
    placement("bread_new", "bread", ClsId::SFood),
    placement("bread_old", "bread", ClsId::SFood),
    placement("noah", "stalker", ClsId::AiStlS),
    placement("safe", "inventory_box", ClsId::SInvBox),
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
      schedules: HashMap::from_iter([(key("noah"), schedule)]),
      ..PlacementParts::default()
    },
    graph: WorldGraph::default(),
    patrols: GamePatrols::default(),
  };
  let items: ItemDefinitions = ItemDefinitions::new([(
    String::from("bread"),
    ItemDefinition {
      visual: Some(String::from("bread")),
      ..ItemDefinition::new(ItemType::Consumable)
    },
  )]);

  let objects: ObjectRegistry = spawn.create_objects(&items);
  let [new, old, noah, safe]: [ObjectId; 4] = [0, 1, 2, 3].map(ObjectId::of_index);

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
}
