use xrf_collections::OrderedMap;
use xrf_error::XrfResult;
use xrf_game_attributes::{AttributeSource, AttributeSources, AttributeValues};
use xrf_game_collision::ObstaclesContext;
use xrf_game_contract::{
  CreatureIntent, MoveInput, MovementAction, MovementCapabilities, MovementHeading, ShotAim, StaminaExertion,
  ViewState, WeaponCommand,
};
use xrf_game_inventory::{Inventory, InventoryMut};
use xrf_game_loop::LoopTime;
use xrf_game_movement::{CharacterBody, Movement, MovementContext, MovementMode, Mover, WalkStance, WalkState};
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_vitals::StaminaLoad;
use xrf_game_weapons::{WeaponShooter, Weapons, WeaponsContext};
use xrf_game_world::{GameWorld, Online, RowMut, Store};
use xrf_math::glam::Vec3;
use xrf_physics::CharacterControllerSettings;

use crate::body::game_knockdowns::GameKnockdowns;
use crate::phase::act_system::ActSystem;
use crate::state::game_holder_inventory::GameHolderInventory;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

/// Writer token of the act phase's channels: only this phase's step holds one, so no other phase writes them.
#[derive(Debug)]
pub(crate) struct ActPhase {
  _private: (),
}

impl GameState {
  /// Steps act `system`, as [`ActSystem`] describes each.
  ///
  /// Movement also calls the listeners of the actor's jumps and landings, and weapons the holders' fired and jammed
  /// callbacks.
  pub(crate) fn step_act(&mut self, system: ActSystem, time: &LoopTime) -> XrfResult<()> {
    let phase: ActPhase = ActPhase { _private: () };

    match system {
      ActSystem::Interact => self.step_interact(&phase, time.tick),
      ActSystem::Obstacles => self.level.obstacles.sync(ObstaclesContext {
        objects: &self.world.objects,
        player: self.world.player,
        is_passable: &|id| {
          self.world.stores.is_fallen(id)
            || self.world.stores.projectiles.contains(id)
            || self.world.stores.rigid_bodies.contains(id)
        },
        shells: self.caches.shells_mut(),
        creatures: &self.static_data.creature_shapes,
        solids: self.static_data.entities.get_solids(),
        physics: &mut self.level.physics,
      }),
      ActSystem::RigidBodies => self.step_rigid_bodies(time)?,
      ActSystem::Knockdowns => {
        let knockdowns: GameKnockdowns<'_> = GameKnockdowns {
          world: &mut self.world,
          level: &mut self.level,
          static_data: &self.static_data,
          time: *time,
        };

        knockdowns.step(self.pool.as_deref(), self.channels.movement_events.write(&phase))?;
      }
      ActSystem::Movement => {
        self.step_movers(time, &phase)?;
        self.tell_movement(time.tick);
      }
      ActSystem::Equip => self.step_equips(time.tick),
      ActSystem::Weapons => {
        // Taken from every creature, a holder or not, so no command waits for a weapon its creature lacks.
        let mut commands: OrderedMap<ObjectId, Vec<WeaponCommand>> =
          self.world.stores.take_requests(time.tick, |row| {
            (!row.weapon.is_empty()).then(|| std::mem::take(&mut row.weapon))
          });

        // A knocked-down holder releases its trigger, lowers its sights and does nothing else with its weapon.
        for (id, _) in self.world.stores.knockdowns.iter() {
          if self.world.stores.weapons.holders.contains(id) {
            commands.insert(
              id,
              vec![
                WeaponCommand::Fire { is_down: false },
                WeaponCommand::Aim { is_down: false },
              ],
            );
          }
        }

        let GameWorld {
          objects,
          player,
          random,
          stores:
            GameStores {
              intents,
              movers,
              character_bodies,
              inventory,
              weapons,
              views,
              attributes,
              ..
            },
          ..
        } = &mut self.world;

        for (id, intent) in intents.iter() {
          let Some(mut holder) = weapons.holders.get_mut(id, time.tick) else {
            continue;
          };
          let shooter: WeaponShooter = match (movers.get(id), character_bodies.get(id)) {
            (Some(mover), Some(body)) => Self::find_shooter(mover, body, intent),
            _ => intent.aim.map_or(holder.shooter, |aim| WeaponShooter {
              aim,
              ..WeaponShooter::default()
            }),
          };

          if holder.shooter != shooter {
            holder.shooter = shooter;
          }
        }

        Weapons::step(
          time,
          WeaponsContext {
            configs: &self.static_data.weapons,
            attributes: &self.static_data.attributes,
            attribute_rows: attributes,
            damage_dealt: self.difficulty.damage_dealt,
            player: *player,
            commands: &commands,
            stores: weapons,
            views,
            objects,
            random,
            inventory: &mut GameHolderInventory {
              inventory: InventoryMut {
                config: &self.static_data.inventory,
                items: &self.static_data.items,
                stores: inventory,
                tick: time.tick,
              },
            },
            hooks: &self.hooks.weapons,
            events: self.channels.weapon_events.write(&phase),
            cues: self.channels.cues.write(&phase),
            shots: self.channels.shots.write(&phase),
            launches: self.channels.launches.write(&phase),
          },
        );
        self.fire_weapon_callbacks(time.tick);
      }
    }

    Ok(())
  }

  /// Has each living creature that asked for it take an item in hand, in id order. A refusal is logged, and the request
  /// of a knocked-down creature is dropped.
  fn step_equips(&mut self, tick: u64) {
    let asked: OrderedMap<ObjectId, ObjectId> = self.world.stores.take_requests(tick, |row| {
      row.equip?;
      row.equip.take()
    });
    let GameWorld {
      objects,
      stores: GameStores {
        inventory, knockdowns, ..
      },
      ..
    } = &mut self.world;
    let mut inventory: InventoryMut<'_> = InventoryMut {
      config: &self.static_data.inventory,
      items: &self.static_data.items,
      stores: inventory,
      tick,
    };

    for (creature, item) in asked {
      if objects.is_alive(creature)
        && !knockdowns.contains(creature)
        && let Err(refusal) = inventory.equip(objects, creature, item)
      {
        log::debug!("{creature} does not take {item} in hand: {refusal}");
      }
    }
  }

  /// Moves every mover by its intent, in id order; the player is moved like any creature.
  ///
  /// A requested launch lifts its creature off the ground. For a mover with stamina, the carried load is updated first,
  /// stamina and a limp limit the movement, and the exertion is reported; one without never tires. A mover without an
  /// intent stays and keeps its heading.
  fn step_movers(&mut self, time: &LoopTime, phase: &ActPhase) -> XrfResult<()> {
    let launches: OrderedMap<ObjectId, Vec3> = self.world.stores.take_requests(time.tick, |row| {
      row.launch?;
      row.launch.take()
    });
    let GameWorld {
      objects,
      stores:
        GameStores {
          intents,
          movers,
          character_bodies,
          stamina,
          inventory,
          views,
          attributes,
          health,
          ..
        },
      ..
    } = &mut self.world;
    let time_factor: f32 = self.progress.time.get_clock().factor;
    let inventory: Inventory<'_> = Inventory {
      config: &self.static_data.inventory,
      items: &self.static_data.items,
      stores: inventory,
    };

    let worn: [&dyn AttributeSource; 1] = [&inventory];
    let sources: AttributeSources<'_> = AttributeSources::new(&self.static_data.attributes, &worn);

    for (id, mut mover) in movers.iter_mut(time.tick) {
      if let Some(launch) = launches.get(&id) {
        mover.launch(*launch);
      }

      if let Some(mut row) = stamina.get_mut(id, time.tick) {
        let values: AttributeValues<'_> = sources.read(&*objects, id, attributes.get(id));
        let load: StaminaLoad = Self::find_load(inventory, &*objects, id, &values);

        if *row.get_load() != load {
          row.set_load(load, &self.static_data.stamina);
        }
      }

      let capabilities: MovementCapabilities = Self::find_capabilities(stamina, health, id);
      let mut body: Option<RowMut<'_, CharacterBody>> = character_bodies.get_mut(id, time.tick);
      let intent: Option<&CreatureIntent> = intents.get(id);
      let input: MoveInput = intent.map(|intent| intent.input).unwrap_or_default();
      let heading: MovementHeading = Self::find_heading(intent, body.as_deref(), objects, id);
      let character: Option<CharacterControllerSettings> = mover
        .needs_character()
        .then(|| {
          self
            .level
            .obstacles
            .find_character(&self.static_data.creature_shapes, objects, id)
        })
        .flatten();
      let look: ViewState = Self::hold_look(views, id, heading, time.tick);
      let mut exertion: StaminaExertion = StaminaExertion::of_creature(id);

      let mut step = |mover: &mut Mover, body: Option<&mut CharacterBody>| {
        Movement::step(
          time,
          MovementContext {
            config: &self.static_data.movement,
            id,
            mover,
            body,
            input: &input,
            heading: heading.turned(look.yaw, look.pitch),
            capabilities,
            character,
            physics: &mut self.level.physics,
            ladders: &self.level.contents.ladders,
            navigation_mesh: self.level.navigation_mesh.as_deref(),
            objects,
            time_factor,
            events: self.channels.movement_events.write(phase),
            exertion: &mut exertion,
          },
        )
      };

      // A mover standing still steps to the same state, which leaves its row unchanged.
      mover.update_if_changed(|mover: &mut Mover| match &mut body {
        Some(body) => body.update_if_changed(|body: &mut CharacterBody| step(mover, Some(body))),
        None => step(mover, None),
      })?;

      if stamina.contains(id) {
        self.channels.exertions.write(phase).push(exertion);
      }
    }

    Ok(())
  }

  /// Returns the heading of creature `id`: its `intent`'s, or that of its `body` or record without one.
  pub(crate) fn find_heading(
    intent: Option<&CreatureIntent>,
    body: Option<&CharacterBody>,
    objects: &ObjectRegistry,
    id: ObjectId,
  ) -> MovementHeading {
    match (intent, body) {
      (Some(intent), _) => intent.heading,
      (None, Some(body)) => body.get_camera().get_heading(),
      (None, None) => objects.get_place(id).map_or_else(MovementHeading::default, |place| {
        MovementHeading::of_angles(place.direction)
      }),
    }
  }

  /// Returns the view of `id`, or the default for a creature without one.
  ///
  /// Its pitch is first clamped so the eye never passes the vertical over `heading`; a kick past the limit is lost.
  fn hold_look(views: &mut Store<ViewState, Online>, id: ObjectId, heading: MovementHeading, tick: u64) -> ViewState {
    let Some(mut view): Option<RowMut<'_, ViewState>> = views.get_mut(id, tick) else {
      return ViewState::default();
    };
    let pitch: f32 = view.pitch.clamp(
      -MovementHeading::MOST_PITCH - heading.pitch,
      MovementHeading::MOST_PITCH - heading.pitch,
    );

    if pitch != view.pitch {
      view.pitch = pitch;
    }

    *view
  }

  /// Returns the movement and aim of a shooter as weapons read them.
  ///
  /// Speed is the walking speed, and zero in flight. A creature moves fast unless it holds the slow-walk key or leans.
  /// It aims where the intent aims, or else from the eye along the view, as `CActor::g_fireParams` does.
  pub(crate) fn find_shooter(mover: &Mover, body: &CharacterBody, intent: &CreatureIntent) -> WeaponShooter {
    let walk: &WalkState = body.get_walk();
    let is_walking: bool = mover.get_mode() == MovementMode::Walk;

    WeaponShooter {
      speed: if is_walking { mover.get_velocity().length() } else { 0.0 },
      aim: intent.aim.unwrap_or_else(|| ShotAim {
        origin: body.get_camera().position,
        direction: body.get_camera().get_forward().normalize_or(Vec3::Z),
      }),
      is_crouched: is_walking && walk.stance != WalkStance::Standing,
      is_accelerated: !intent.input.get_keys().is_held(MovementAction::Accel) && walk.lean.is_none(),
    }
  }
}
