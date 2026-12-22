use xrf_game_behaviour::{AttackContext, AttackController, HitReaction};
use xrf_game_contract::{CreatureIntent, MoveInput, ShotAim};
use xrf_game_inventory::Inventory;
use xrf_game_loop::LoopTime;
use xrf_game_movement::MovementMode;
use xrf_game_navigation::{
  FormationContext, FormationSlots, MoveRequest, NavigationStores, PatrolContext, PatrolRoutes, Steering,
  SteeringContext, SteeringOutput,
};
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::phase::think_system::ThinkSystem;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

impl GameState {
  /// Steps think `system`: patrols and formations decide where they send their followers, creatures told to attack pull
  /// their triggers through their requests, or every creature that walks by its own mind has its intent written.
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
      ThinkSystem::Intent => {
        let creatures: Vec<ObjectId> = self
          .world
          .stores
          .movers
          .iter()
          .filter(|(_, mover)| mover.get_mode() == MovementMode::NavWalk)
          .map(|(id, _)| id)
          .collect();

        for creature in creatures {
          self.think_intent(creature, time);
        }
      }
    }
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
    let reaction: Option<HitReaction> = self
      .world
      .stores
      .memories
      .get(creature)
      .and_then(|memory| HitReaction::find(memory, time));
    let request: Option<MoveRequest> = self.pick_move(creature, reaction);
    let focus: Option<Vec3> = Self::pick_focus(aim, reaction);
    let GameStores {
      intents, navigation, ..
    } = &mut self.world.stores;
    let steered: Option<SteeringOutput> = Steering::steer(
      time,
      SteeringContext {
        id: creature,
        request,
        focus,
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

    slots
      .get(creature)
      .and_then(|slot| slot.goal)
      .or_else(|| routes.get(creature).map(|route| route.goal))
      .map(MoveRequest::Go)
  }

  /// Picks the point a creature turns to whatever moves it, the strongest first: where it aims, then who struck it;
  /// `None` for one that faces its way.
  fn pick_focus(aim: Option<ShotAim>, reaction: Option<HitReaction>) -> Option<Vec3> {
    aim
      .map(|aim| aim.origin + aim.direction)
      .or_else(|| reaction.map(|reaction| reaction.striker))
  }
}
