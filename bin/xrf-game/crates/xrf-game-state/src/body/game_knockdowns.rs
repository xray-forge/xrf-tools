use xrf_collections::OrderedMap;
use xrf_error::XrfResult;
use xrf_game_contract::Hit;
use xrf_game_loop::LoopTime;
use xrf_game_movement::{Knockback, KnockbackContext, Knockdown, KnockdownContext, Knockdowns, MoverEvent, NavFloor};
use xrf_game_objects::ObjectId;
use xrf_game_world::GameWorld;
use xrf_job::parallel::ThreadPool;
use xrf_math::glam::Vec3;

use crate::body::creature_poser::CreaturePoser;
use crate::body::game_knockdown_bodies::GameKnockdownBodies;
use crate::state::game_static_data::GameStaticData;
use crate::state::game_stores::GameStores;
use crate::state::level::game_level_state::GameLevelState;
use crate::state::level::game_nav_floor::GameNavFloor;

/// What movement's knockdowns are lent of the game's state for a step.
pub(crate) struct GameKnockdowns<'a> {
  pub(crate) world: &'a mut GameWorld<GameStores>,
  pub(crate) level: &'a mut GameLevelState,
  pub(crate) static_data: &'a GameStaticData,
  pub(crate) time: LoopTime,
}

impl GameKnockdowns<'_> {
  /// Falls those down a tick on, side by side on `pool`, and gets up those that lay long enough, telling their landings
  /// to `events`.
  pub(crate) fn step(self, pool: Option<&ThreadPool>, events: &mut Vec<MoverEvent>) -> XrfResult {
    let is_falling: bool = Knockdowns::count_falling(&self.world.stores.knockdowns, &self.world.objects) > 0;

    self.run(|mut context, _| match pool.filter(|_| is_falling) {
      Some(pool) => pool.install(|| Knockdowns::step(&mut context, events)),
      None => Knockdowns::step(&mut context, events),
    })
  }

  /// Moves those `hits` struck, and has those `asked` fall and every one of the dead.
  pub(crate) fn knock_back(self, hits: &[Hit], asked: &OrderedMap<ObjectId, Vec3>) -> XrfResult {
    let static_data: &GameStaticData = self.static_data;

    self.run(|context, bodies| {
      Knockback::step(KnockbackContext {
        hits,
        asked,
        knockdown: context,
        get_build: &|section| static_data.get_build(section),
        find_part: &|id, bone| bodies.find_part(id, bone),
      })
    })
  }

  fn run<T>(self, run: impl FnOnce(KnockdownContext<'_>, &GameKnockdownBodies<'_>) -> T) -> T {
    let Self {
      world,
      level,
      static_data,
      time,
    } = self;
    let GameWorld {
      objects,
      player,
      stores:
        GameStores {
          movers,
          character_bodies,
          knockdowns,
          bodies,
          animation,
          ..
        },
      ..
    } = world;
    let floor: Option<GameNavFloor<'_>> = level.navigation_grid.as_ref().map(|grid| GameNavFloor { grid });
    let is_player_down: bool = knockdowns
      .get(*player)
      .is_some_and(|down: &Knockdown| !down.is_rising());
    let ragdolls: GameKnockdownBodies<'_> = GameKnockdownBodies {
      poser: CreaturePoser {
        bodies,
        motions: &animation.motions,
        time,
      },
      obstacles: &level.obstacles,
      creatures: &static_data.creature_shapes,
      player: (!is_player_down).then_some(*player),
    };

    run(
      KnockdownContext {
        time,
        config: &static_data.movement,
        knockdowns,
        movers,
        bodies: character_bodies,
        objects,
        physics: &mut level.physics,
        ragdolls: &ragdolls,
        floor: floor.as_ref().map(|floor| floor as &dyn NavFloor),
      },
      &ragdolls,
    )
  }
}
