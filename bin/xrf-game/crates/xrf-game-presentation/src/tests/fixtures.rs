//! Test fixtures: the crate's console on its own, a server with loads to report, and a game with objects to search.

use std::sync::Arc;

use xray_spawn::{ClsId, SpawnId};
use xrf_game_inventory::{InventoryConfig, ItemDefinition, ItemDefinitions};
use xrf_game_objects::{ObjectBox, ObjectCreature, ObjectId, ObjectPlace, ObjectRecord, ObjectRegistry};
use xrf_game_server::fixtures::fixture_game_server::create_server;
use xrf_game_server::{GameLoadId, GameLoadSource, GameServer, GameServerNotice};
use xrf_game_state::fixtures::fixture_states::{player_id, record, state, static_data_mut};
use xrf_game_state::{GameRules, GameState};
use xrf_logging::{LogFilter, LogLevels};
use xrf_math::glam::Vec3;

use crate::console::game_console::GameConsole;
use crate::fixtures::fixture_played::{GamePlayedAssembly, GamePlayedFixture};
use crate::fixtures::fixture_presentation::temporary_directory;
use crate::load::game_presentation_load::GamePresentationLoad;

/// Creates the crate's console with log commands from the default rules, without the tools' commands or state.
///
/// It is not installed as the logger's console.
pub(crate) fn console() -> GameConsole {
  GameConsole::new(
    Arc::new(LogLevels::new(LogFilter::without_directives())),
    Box::new(GameConsole::create_registry()),
  )
}

/// Assembly that plays the crate's console without the tools.
#[derive(Default)]
pub(crate) struct GamePresentationAssembly;

impl GamePlayedAssembly for GamePresentationAssembly {
  fn create_console(&self) -> GameConsole {
    console()
  }
}

/// Played game with only the crate's console.
pub(crate) type Played = GamePlayedFixture<GamePresentationAssembly>;

/// Creates a server with no game, over a missing tree.
pub(crate) fn create_idle_server() -> GameServer<GamePresentationLoad> {
  create_server(temporary_directory("no-tree"))
}

/// Begins a load on `server` and returns its unique id.
pub(crate) fn begin_load(server: &mut GameServer<GamePresentationLoad>) -> GameLoadId {
  server.start_spawn("all", GameLoadSource::new_game(Some(7), GameRules::default()));

  server
    .take_notices()
    .iter()
    .find_map(|notice| match notice {
      GameServerNotice::Loading { load, .. } => Some(*load),
      _ => None,
    })
    .expect("a start is told as a load")
}

/// Section of a rifle for slot 3.
pub(crate) const RIFLE: &str = "wpn_test";

/// Creates a test game that knows `RIFLE`, with its player alive and online and living stalker 0 at the player's place.
pub(crate) fn armed_game() -> GameState {
  let mut game: GameState = state();
  let rifle: ItemDefinition = ItemDefinition {
    slot: Some(InventoryConfig::RIFLE_SLOT),
    ..ItemDefinition::new(ClsId::WpAk74)
  };

  static_data_mut(&mut game).items = Arc::new(ItemDefinitions::new([(String::from(RIFLE), rifle)]));

  let objects: &mut ObjectRegistry = &mut game.world.objects;

  objects.set_creature(player_id(), ObjectCreature { health: 1.0 });
  objects.set_creature(ObjectId::of_index(0), ObjectCreature { health: 1.0 });
  objects.bring_online(player_id(), 0);

  game
}

/// Creates an online object of `section` and `class`, `ahead` metres along `+z` of the player on the same level.
pub(crate) fn create(game: &mut GameState, section: &str, class: ClsId, ahead: f32) -> ObjectId {
  let objects: &mut ObjectRegistry = &mut game.world.objects;
  let standing: ObjectPlace = objects.get_place(player_id()).expect("the player stands somewhere");
  let id: ObjectId = objects
    .create(
      ObjectRecord {
        section: String::from(section),
        ..record(
          String::from("holder"),
          class,
          standing.position + Vec3::Z * ahead,
          SpawnId::NONE,
        )
      },
      standing.level,
    )
    .expect("an id");

  objects.bring_online(id, 0);

  id
}

/// Creates a rifle held by `holder`.
pub(crate) fn rifle_in(game: &mut GameState, holder: ObjectId) -> ObjectId {
  let rifle: ObjectId = create(game, RIFLE, ClsId::WpAk74, 0.0);

  game.world.objects.transfer(rifle, Some(holder), 0);

  rifle
}

/// Creates an inventory box with `row`, `ahead` metres along `+z`.
pub(crate) fn inventory_box(game: &mut GameState, row: ObjectBox, ahead: f32) -> ObjectId {
  let id: ObjectId = create(game, "inventory_box", ClsId::SInvBox, ahead);

  game.world.objects.set_box(id, row);

  id
}
