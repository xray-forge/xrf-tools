//! Start of a new game without a tree on disk: an in-memory spawn, its configs as text and the pin of the opened game.
//! Opening the same configs and spawn from a tree gives the same game.

use uuid::{Uuid, uuid};
use xrf_game_graph::{GameGraph, GameGraphLevel, GamePatrols};
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry};
use xrf_math::glam::Vec3;
use xrf_spawn::{ClsId, SpawnId, SpawnPlacedObjects};

use crate::fixtures::fixture_states::{LEVEL, graph_named, record};
use crate::spawn::game_spawn::GameSpawn;
use crate::spawn::game_spawn_start::GameSpawnStart;

/// Empty `system.ltx`. A new game then uses the defaults of Call of Pripyat or xrf-engine for each missing section and
/// file, and logs each as an issue.
pub const SYSTEM: &str = "";

/// Name of the actor's level in the game graph and of its directory under a tree's `levels`.
pub const LEVEL_NAME: &str = "floor";

/// Name of the level the graph's one edge leads to, without files in any tree.
const NEXT_LEVEL_NAME: &str = "beyond";

/// Name of the spawn.
pub const SPAWN: &str = "test";

/// GUID of the spawn the games open from.
pub const SPAWN_GUID: Uuid = uuid!("5b0c1c2e-4f63-4c1a-9d2b-7e3f7a1d0c41");

/// Seed of every game the tests open.
pub const SEED: u64 = 7;

/// Place of the actor and of the level's start camera on the floor, away from the graph's vertex at the origin.
pub const START: Vec3 = Vec3::new(3.0, 0.0, 4.0);

/// Digest of the new game of [`spawn_start`] at tick 0, opened from a tree or from text configs.
///
/// It changes with what a new game reads from its configs and spawn, how the state is built from it, and the digested
/// data. Older recordings then differ at their first digest: record the replays kept as checks again, then set the new
/// digest here.
pub const OPENED: &str = "8f390af9695dacd7";

/// Value of each field in the opened game, which shows what moved when [`OPENED`] changes.
pub const OPENED_FIELDS: &str = "
  tick e754364a
  world.objects.records fffb21a7
  world.objects.creatures e754364a
  world.objects.ammo e754364a
  world.objects.items e754364a
  world.objects.weapons e754364a
  world.objects.boxes e754364a
  world.objects.schedules e754364a
  world.objects.groups e754364a
  world.objects.members e754364a
  world.objects.traders e754364a
  world.objects.visuals e754364a
  world.objects.used_characters e754364a
  world.objects.online e754364a
  world.objects.teleports 41bb2531
  world.objects.cuts 41bb2531
  world.objects.levels 27a5cdb0
  world.objects.parents e754364a
  world.objects.children e754364a
  world.objects.on_level 8bb85795
  world.objects.ids 427fd724
  world.player e754364a
  world.random.seed 9c1d4b81
  world.stores.intents baabbfb6
  world.stores.requests e754364a
  world.stores.movers 999c8c4d
  world.stores.character_bodies 968e8a8a
  world.stores.knockdowns e754364a
  world.stores.stamina 4d9eec77
  world.stores.inventory d22eedd7
  world.stores.weapons 1dbcf648
  world.stores.bullets e754364a
  world.stores.blasts e754364a
  world.stores.health 01c0ed0b
  world.stores.attributes e754364a
  world.stores.effects e754364a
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
  progress.transfers e754364a
  progress.life_changes e754364a
  progress.emitted_events e754364a
  rules.difficulty 27d9dcee
  level.graph_level daef44ee
  level.entered ec8a6283
";

/// Builds the start of spawn [`SPAWN`] with `guid` in memory, in the form `GameSpawnStart::of_spawn` gives a spawn
/// file.
///
/// It has the fixtures' graph with the level [`LEVEL_NAME`], and only the actor at [`START`], on the graph's vertex
/// there. Without spawn objects, the start finds no ladder, custom data or smart terrain.
pub fn spawn_start(guid: Uuid) -> GameSpawnStart {
  let graph: GameGraph = graph_named(LEVEL_NAME, NEXT_LEVEL_NAME);
  let level: GameGraphLevel = graph
    .get_levels()
    .iter()
    .find(|level| level.id == LEVEL)
    .cloned()
    .expect("the graph's level");
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let player: ObjectId = objects
    .create(
      ObjectRecord {
        section: String::from("actor"),
        ..record(String::from("actor"), ClsId::SActor, START, SpawnId(0))
      },
      Some(LEVEL),
    )
    .expect("the actor's record");

  GameSpawnStart {
    name: String::from(SPAWN),
    spawn: GameSpawn {
      guid,
      placed: SpawnPlacedObjects {
        levels: Vec::new(),
        objects: Vec::new(),
        total: 0,
        skipped: Vec::new(),
      },
      graph,
      patrols: GamePatrols::default(),
    },
    objects,
    player,
    level,
  }
}
