use xrf_game_behaviour::{AttackContext, AttackController, HitReaction};
use xrf_game_contract::{CreatureIntent, MoveInput, ShotAim};
use xrf_game_inventory::Inventory;
use xrf_game_loop::LoopTime;
use xrf_game_movement::{MovementMode, Mover};
use xrf_game_navigation::{
  FormationContext, FormationSlots, MoveRequest, MoveSource, NavigationStores, PathContext, PathPlanner, PathRequest,
  PatrolContext, PatrolRoutes, Steering, SteeringContext, SteeringOutput,
};
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::phase::think_system::ThinkSystem;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

impl GameState {
  /// Steps think `system`: patrols and formations decide where they send their followers, creatures told to attack pull
  /// their triggers through their requests, the ways of those sent somewhere are kept and searched, or every creature
  /// that walks by its own mind has its intent written.
  pub(crate) fn step_think(&mut self, system: ThinkSystem, time: &LoopTime) {
    match system {
      ThinkSystem::Patrol => PatrolRoutes::step(
        time,
        PatrolContext {
          patrols: &self.static_data.patrols,
          stores: &mut self.world.stores.navigation,
          seed: self.world.random.get_seed(),
        },
      ),
      ThinkSystem::Formation => FormationSlots::step(
        time,
        FormationContext {
          config: &self.static_data.navigation,
          stores: &mut self.world.stores.navigation,
          objects: &self.world.objects,
        },
        self.level.navigation_grid.as_ref(),
      ),
      ThinkSystem::Attack => {
        let GameStores {
          attacks,
          requests,
          inventory,
          ..
        } = &mut self.world.stores;

        AttackController::think(
          time,
          AttackContext {
            orders: attacks,
            objects: &self.world.objects,
            inventory: Inventory {
              config: &self.static_data.inventory,
              items: &self.static_data.items,
              stores: inventory,
            },
            requests,
          },
        );
      }
      ThinkSystem::Path => {
        let requests: Vec<PathRequest> = self
          .find_nav_walkers()
          .into_iter()
          .filter(|creature| self.world.objects.is_alive(*creature))
          .filter_map(|id| match self.pick_move(id, self.find_reaction(id, time))? {
            MoveRequest::Go { source, goal } => Some(PathRequest { id, source, goal }),
            MoveRequest::Hold => None,
          })
          .collect();

        PathPlanner::step(
          time,
          PathContext {
            requests: &requests,
            config: &self.static_data.navigation,
            paths: &mut self.world.stores.navigation.paths,
            objects: &self.world.objects,
            navigation_grid: self.level.navigation_grid.as_ref(),
          },
        );
      }
      ThinkSystem::Intent => {
        for creature in self.find_nav_walkers() {
          self.think_intent(creature, time);
        }
      }
    }
  }

  /// Returns every creature that walks the AI map by its own mind, in id order.
  fn find_nav_walkers(&self) -> Vec<ObjectId> {
    self
      .world
      .stores
      .movers
      .iter()
      .filter(|(_, mover)| mover.get_mode() == MovementMode::NavWalk)
      .map(|(id, _)| id)
      .collect()
  }

  /// Returns `creature`'s reaction to a hit at the tick of `time`; `None` while it has none.
  fn find_reaction(&self, creature: ObjectId, time: &LoopTime) -> Option<HitReaction> {
    self
      .world
      .stores
      .memories
      .get(creature)
      .and_then(|memory| HitReaction::find(memory, time))
  }

  /// Writes `creature`'s intent whole at the tick of `time` from what its sources ask now, so nothing asked before
  /// lingers in it: where its strongest source moves it, what it turns to and where it aims. One asked nothing has no
  /// intent and stands as it faces. A dead one's sources end with its intent.
  fn think_intent(&mut self, creature: ObjectId, time: &LoopTime) {
    if !self.world.objects.is_alive(creature) {
      self.world.stores.end_creature(creature);

      return;
    }

    let aim: Option<ShotAim> = self
      .world
      .stores
      .attacks
      .get(creature)
      .and_then(|order| AttackController::find_aim(&self.world.objects, creature, order));
    let reaction: Option<HitReaction> = self.find_reaction(creature, time);
    let request: Option<MoveRequest> = self.pick_move(creature, reaction);
    let focus: Option<Vec3> = Self::pick_focus(aim, reaction);
    let GameStores {
      intents,
      navigation,
      movers,
      ..
    } = &mut self.world.stores;
    let steered: Option<SteeringOutput> = Steering::steer(
      time,
      SteeringContext {
        id: creature,
        request,
        focus,
        velocity: movers.get(creature).map_or(Vec3::ZERO, Mover::get_velocity),
        config: &self.static_data.navigation,
        paths: &mut navigation.paths,
        objects: &self.world.objects,
        navigation_grid: self.level.navigation_grid.as_ref(),
      },
    );
    let Some(SteeringOutput { velocity, heading }) = steered.filter(|_| request.is_some() || focus.is_some()) else {
      intents.remove(creature);

      return;
    };
    let intent: CreatureIntent = CreatureIntent {
      input: MoveInput::Velocity(velocity),
      heading,
      aim,
    };

    if intents.get(creature) != Some(&intent) {
      intents.insert(creature, intent, time.tick);
    }
  }

  /// Picks what moves `creature`, the strongest first: the hit it reacts to, which holds it, its formation slot, then
  /// its patrol; `None` for one nothing moves.
  fn pick_move(&self, creature: ObjectId, reaction: Option<HitReaction>) -> Option<MoveRequest> {
    let NavigationStores {
      routes,
      slots,
      paths: _,
    } = &self.world.stores.navigation;

    if reaction.is_some() {
      return Some(MoveRequest::Hold);
    }

    let slot: Option<MoveRequest> = slots
      .get(creature)
      .and_then(|slot| slot.goal)
      .map(|goal| MoveRequest::Go {
        source: MoveSource::Formation,
        goal,
      });

    slot.or_else(|| {
      routes.get(creature).map(|route| MoveRequest::Go {
        source: MoveSource::Patrol,
        goal: route.goal,
      })
    })
  }

  /// Picks the point a creature turns to whatever moves it, the strongest first: where it aims, then who struck it;
  /// `None` for one that faces its way.
  fn pick_focus(aim: Option<ShotAim>, reaction: Option<HitReaction>) -> Option<Vec3> {
    aim
      .map(|aim| aim.origin + aim.direction)
      .or_else(|| reaction.map(|reaction| reaction.striker))
  }
}
