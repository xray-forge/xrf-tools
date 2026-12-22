use xrf_error::XrfResult;
use xrf_game_behaviour::{AttackContext, AttackController, HitReaction};
use xrf_game_contract::{CreatureIntent, MoveInput, ShotAim};
use xrf_game_inventory::Inventory;
use xrf_game_loop::LoopTime;
use xrf_game_movement::{MovementMode, Mover};
use xrf_game_navigation::{
  CrowdContext, CrowdMember, FormationContext, FormationSlots, GiveWayContext, GiveWayPlanner, MoveRequest,
  PathContext, PathPlanner, PathRequest, PatrolContext, PatrolRoutes, Steering, SteeringContext, SteeringOutput,
};
use xrf_game_objects::ObjectId;
use xrf_game_world::GameWorld;
use xrf_math::glam::Vec3;

use crate::phase::think_system::ThinkSystem;
use crate::state::game_attack_bodies::GameAttackBodies;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

/// The think phase as the writer of its channels: only its step holds one, so no other phase writes them.
#[derive(Debug)]
pub(crate) struct ThinkPhase {
  _private: (),
}

impl GameState {
  /// Steps think `system`: patrols and formations decide where they send their followers, everyone is gathered where
  /// they stand, those blocked ask others aside, creatures told to attack pull their triggers and leap through their
  /// requests, or strike with their bodies, the ways of those sent somewhere are kept and searched, or every creature
  /// that walks by its own mind has its intent written.
  pub(crate) fn step_think(&mut self, system: ThinkSystem, time: &LoopTime) -> XrfResult<()> {
    let phase: ThinkPhase = ThinkPhase { _private: () };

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
      ThinkSystem::Crowd => {
        let GameWorld {
          objects,
          stores,
          player,
          ..
        } = &self.world;

        self.level.crowd.gather(
          stores
            .movers
            .iter()
            .filter(|(id, _)| objects.is_alive(*id) && !stores.is_fallen(*id))
            .map(|(id, mover)| CrowdMember {
              id,
              velocity: mover.get_velocity(),
              is_player: id == *player,
            }),
          CrowdContext {
            objects,
            config: &self.static_data.navigation,
            stores: &stores.navigation,
            navigation_grid: self.level.navigation_grid.as_ref(),
          },
        );
      }
      ThinkSystem::GiveWay => GiveWayPlanner::step(
        time,
        GiveWayContext {
          objects: &self.world.objects,
          config: &self.static_data.navigation,
          stores: &mut self.world.stores.navigation,
          crowd: &self.level.crowd,
          navigation_grid: self.level.navigation_grid.as_ref(),
        },
      ),
      ThinkSystem::Attack => {
        let GameStores {
          attacks,
          requests,
          inventory,
          movers,
          staggers,
          ..
        } = &mut self.world.stores;

        AttackController::think(
          time,
          AttackContext {
            monsters: &self.static_data.monster_attacks,
            orders: attacks,
            objects: &self.world.objects,
            inventory: Inventory {
              config: &self.static_data.inventory,
              items: &self.static_data.items,
              stores: inventory,
            },
            bodies: &GameAttackBodies {
              movers,
              staggers,
              tick: time.tick,
              objects: &self.world.objects,
              creatures: &self.static_data.creature_shapes,
              locomotion: &self.static_data.navigation.locomotion,
              obstacles: &self.level.obstacles,
              physics: &self.level.physics,
            },
            requests,
            strikes: self.channels.strikes.write(&phase),
          },
        )?;
      }
      ThinkSystem::Path => {
        let requests: Vec<PathRequest> = self
          .find_thinkers()
          .into_iter()
          .filter(|creature| self.world.objects.is_alive(*creature))
          .filter_map(|id| match self.find_move(id, time)? {
            MoveRequest::Go { source, goal } => Some(PathRequest { id, source, goal }),
            MoveRequest::Hold => None,
          })
          .collect();

        PathPlanner::step(
          time,
          PathContext {
            requests: &requests,
            paths: &mut self.world.stores.navigation.paths,
            objects: &self.world.objects,
            crowd: &self.level.crowd,
            navigation_grid: self.level.navigation_grid.as_ref(),
          },
        );
      }
      ThinkSystem::Intent => {
        for creature in self.find_thinkers() {
          self.think_intent(creature, time);
        }
      }
    }

    Ok(())
  }

  /// Returns what moves `creature` at the tick of `time`: a fall, a stagger or the hit it reacts to, which hold it,
  /// else its strongest goal source; `None` for one nothing moves.
  pub fn find_move(&self, creature: ObjectId, time: &LoopTime) -> Option<MoveRequest> {
    let GameStores { movers, staggers, .. } = &self.world.stores;
    let is_off_feet: bool = movers
      .get(creature)
      .is_some_and(|mover| matches!(mover.get_mode(), MovementMode::Falling | MovementMode::Down));
    let is_staggering: bool = staggers
      .get(creature)
      .is_some_and(|stagger| stagger.find_motion(time.tick).is_some());

    if is_off_feet || is_staggering || self.find_reaction(creature, time).is_some() {
      return Some(MoveRequest::Hold);
    }

    self
      .world
      .stores
      .navigation
      .find_request(creature)
      .map(|PathRequest { source, goal, .. }| MoveRequest::Go { source, goal })
  }

  /// Returns every creature that moves by its own mind, on the AI map or off its feet, in id order.
  fn find_thinkers(&self) -> Vec<ObjectId> {
    let GameStores {
      movers,
      character_bodies,
      ..
    } = &self.world.stores;

    movers
      .iter()
      .filter(|(id, mover)| match mover.get_mode() {
        MovementMode::NavWalk | MovementMode::Falling => true,
        MovementMode::Down => !character_bodies.contains(*id),
        MovementMode::Fly | MovementMode::Walk => false,
      })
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
    let request: Option<MoveRequest> = self.find_move(creature, time);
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
        crowd: &self.level.crowd,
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

  /// Picks the point a creature turns to whatever moves it, the strongest first: where it aims, then who struck it;
  /// `None` for one that faces its way.
  fn pick_focus(aim: Option<ShotAim>, reaction: Option<HitReaction>) -> Option<Vec3> {
    aim
      .map(|aim| aim.origin + aim.direction)
      .or_else(|| reaction.map(|reaction| reaction.striker))
  }
}
