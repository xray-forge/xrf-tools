//! Start of a new game without a tree on disk: a world in memory, its configs as text and the pin of the opened game.
//! Opening the same configs and world from a tree gives the same game.

use xrf_collections::BTreeMap;
use xrf_game_graph::{GraphLevel, WorldGraph};
use xrf_game_objects::{EntityName, ObjectId, ObjectRecord, ObjectRegistry};
use xrf_math::glam::Vec3;

use crate::fixtures::fixture_states::{graph_named, record};
use crate::spawn::game_placements::GamePlacements;
use crate::spawn::game_world_start::GameWorldStart;

/// Empty `system.ltx`. A new game then uses the defaults of Call of Pripyat or xrf-engine for each missing section and
/// file, and logs each as an issue.
pub const SYSTEM: &str = "";

/// Name of the actor's level in the game graph and of its directory under a tree's `levels`.
pub const LEVEL_NAME: &str = "floor";

/// Name of the level the graph's one edge leads to.
pub const NEXT_LEVEL_NAME: &str = "beyond";

/// Seed of every game the tests open.
pub const SEED: u64 = 7;

/// Place of the actor on the floor, away from the graph's vertex at the origin.
pub const START: Vec3 = Vec3::new(3.0, 0.0, 4.0);

/// Digest of the new game of [`world_start`] at tick 0, opened from a tree or from text configs.
///
/// It changes with what a new game reads from its configs and world, how the state is built from it, and the digested
/// data. Older recordings then differ at their first digest: record the replays kept as checks again, then set the new
/// digest here.
pub const OPENED: &str = "a907e42dfc579571";

/// Value of each field in the opened game, which shows what moved when [`OPENED`] changes.
pub const OPENED_FIELDS: &str = "
  tick e754364a
  world.objects.records 00fe24d2
  world.objects.creatures e754364a
  world.objects.ammo e754364a
  world.objects.items e754364a
  world.objects.weapons e754364a
  world.objects.secondary_weapons e754364a
  world.objects.boxes e754364a
  world.objects.schedules e754364a
  world.objects.groups e754364a
  world.objects.members e754364a
  world.objects.traders e754364a
  world.objects.visuals e754364a
  world.objects.used_characters e754364a
  world.objects.online e754364a
  world.objects.teleports e754364a
  world.objects.cuts e754364a
  world.objects.levels ba155f41
  world.objects.parents e754364a
  world.objects.children e754364a
  world.objects.on_level f0315b50
  world.objects.keys dbfa2a37
  world.objects.ids 427fd724
  world.player e754364a
  world.random.seed 9c1d4b81
  world.stores.intents baabbfb6
  world.stores.requests e754364a
  world.stores.movers 999c8c4d
  world.stores.character_bodies 769592f3
  world.stores.knockdowns e754364a
  world.stores.stamina 52fcd943
  world.stores.inventory 4b9f86c8
  world.stores.weapons 1dbcf648
  world.stores.bullets e754364a
  world.stores.projectiles e754364a
  world.stores.rigid_bodies e754364a
  world.stores.explosions e754364a
  world.stores.health 01c0ed0b
  world.stores.attributes e754364a
  world.stores.effects e754364a
  world.stores.effect_requests e754364a
  world.stores.views 065ecc4c
  world.stores.attacks e754364a
  world.stores.staggers e754364a
  world.stores.memories e754364a
  world.stores.scripts 479166a0
  world.stores.last_steps e754364a
  world.stores.navigation d22eedd7
  world.stores.alife bbe13be6
  world.stores.animation dbfa2a37
  world.stores.bodies dbfa2a37
  world.stores.volumes e754364a
  world.stores.corpses e754364a
  world.stores.factions e754364a
  progress.time.clock 07de0e47
  progress.time.elapsed e754364a
  progress.time.tick e754364a
  progress.facts.stored e754364a
  progress.facts.changed e754364a
  progress.world_rules.rows e754364a
  progress.world_rules.redefined e754364a
  progress.state_machines.rows e754364a
  progress.state_machines.changed e754364a
  progress.state_machines.requests e754364a
  progress.state_machines.redefined e754364a
  progress.state_machines.last_number ec8a6283
  progress.transfers e754364a
  progress.life_changes e754364a
  progress.emitted_events e754364a
  rules.difficulties e754364a
  level.graph_level 2404dd54
  level.entered ec8a6283
";

/// Builds the start of a new game in memory, in the form `GameWorldStart::place` gives that of a tree.
///
/// It has the fixtures' graph with the level [`LEVEL_NAME`], and only the actor at [`START`], on the graph's vertex
/// there. Without placements, the start finds no ladder, custom data or smart terrain.
pub fn world_start() -> GameWorldStart {
  let graph: WorldGraph = graph_named(LEVEL_NAME, NEXT_LEVEL_NAME);
  let level: GraphLevel = graph.find_level(LEVEL_NAME).cloned().expect("the graph's level");
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let player: ObjectId = objects
    .create(
      ObjectRecord {
        entity: EntityName::new("actor"),
        ..record(String::from("actor"), "actor", START)
      },
      Some(level.id),
    )
    .expect("the actor's record");

  GameWorldStart {
    graph,
    contents: BTreeMap::new(),
    placed: GamePlacements::default(),
    level_placed: GamePlacements::default(),
    objects,
    player,
    level,
  }
}
