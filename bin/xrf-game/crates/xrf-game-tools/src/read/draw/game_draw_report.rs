use std::sync::Arc;

use xrf_collections::BTreeSet;
use xrf_game_graph::{LevelId, WorldGraph};
use xrf_game_movement::MovementLadder;
use xrf_game_objects::PlacementKey;
use xrf_game_server::{GameCreatureFall, GameCreaturePath};
use xrf_game_state::GameProjectile;
use xrf_game_volumes::LevelVolume;
use xrf_math::glam::Vec3;
use xrf_navigation_mesh::NavigationMesh;

use crate::read::draw::game_draw_body::GameDrawBody;
use crate::read::draw::game_draw_squad::GameDrawSquad;
use crate::read::draw::game_draw_switch::GameDrawSwitch;

/// State of the requested kinds for drawing, in engine space; other kinds are empty.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct GameDrawReport {
  /// Graph level shown; `None` when the graph has no vertices there.
  pub(crate) level: Option<LevelId>,
  pub(crate) squads: Vec<GameDrawSquad>,
  /// Smart terrain positions on the shown level.
  pub(crate) smarts: Vec<Vec3>,
  /// Switch distances and objects; `None` when not requested or without an actor record.
  pub(crate) switch: Option<GameDrawSwitch>,
  /// Whole game graph, shared because it never changes during a game.
  pub(crate) graph: Option<Arc<WorldGraph>>,
  /// Ladders of the shown level.
  pub(crate) ladders: Vec<MovementLadder>,
  /// Volumes of the shown level, shared because they never change on a level.
  pub(crate) volumes: Option<Arc<[LevelVolume]>>,
  /// Placements of the volumes that hold somebody.
  pub(crate) occupied: BTreeSet<PlacementKey>,
  /// Paths of creatures sent somewhere, nearest to the player first.
  pub(crate) paths: Vec<GameCreaturePath>,
  /// Creatures off their feet or worn down by hits, nearest to the player first.
  pub(crate) falls: Vec<GameCreatureFall>,
  /// Loose items that fall, in id order.
  pub(crate) bodies: Vec<GameDrawBody>,
  /// Projectiles in flight, in id order.
  pub(crate) projectiles: Vec<GameProjectile>,
  /// Navigation mesh of the shown level, shared because it never changes on a level.
  pub(crate) navigation: Option<Arc<NavigationMesh>>,
}
