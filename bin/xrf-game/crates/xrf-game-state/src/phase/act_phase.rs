use xrf_collections::OrderedMap;
use xrf_error::XrfResult;
use xrf_game_attributes::AttributeValues;
use xrf_game_collision::ObstaclesContext;
use xrf_game_contract::{
  CreatureIntent, MoveInput, MovementAction, MovementCapabilities, MovementHeading, ShotAim, StaminaExertion,
  ViewState, WeaponCommand,
};
use xrf_game_inventory::{Inventory, InventoryMut};
use xrf_game_loop::LoopTime;
use xrf_game_movement::{
  CharacterBody, Movement, MovementContext, MovementMode, Mover, NavFloor, WalkStance, WalkState,
};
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
use crate::state::level::game_nav_floor::GameNavFloor;

/// The act phase as the writer of its channels: only its step holds one, so no other phase writes them.
#[derive(Debug)]
pub(crate) struct ActPhase {
  _private: (),
}

impl GameState {
  /// Steps act `system`: each creature's use key acts on what it looks at; online props and creatures stand as
  /// obstacles where the registry puts them; those off their feet fall, lie and get up; each mover moves as its intent
  /// asks, facing its heading turned by its view, telling its steps and what it exerted, and the actor's jumps and
  /// landings go to their listeners; or every holder's firearm takes the aim its intent gives and the commands its
  /// requests give and fires, its events, shots and sounds handed on and its holder's fired and jammed callbacks fired.
  pub(crate) fn step_act(&mut self, system: ActSystem, time: &LoopTime) -> XrfResult<()> {
    let phase: ActPhase = ActPhase { _private: () };

    match system {
      ActSystem::Interact => self.step_interact(&phase, time.tick),
      ActSystem::Obstacles => self.level.obstacles.sync(ObstaclesContext {
        objects: &self.world.objects,
        player: self.world.player,
        is_fallen: &|id| self.world.stores.is_fallen(id),
        shells: self.caches.shells_mut(),
        creatures: &self.static_data.creature_shapes,
        physics: &mut self.level.physics,
      }),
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
      ActSystem::Weapons => {
        // Taken from every creature asked, a holder or not, so none waits for hands its creature lacks.
        let mut commands: OrderedMap<ObjectId, Vec<WeaponCommand>> =
          self.world.stores.take_requests(time.tick, |row| {
            (!row.weapon.is_empty()).then(|| std::mem::take(&mut row.weapon))
          });

        // One off its feet lets its trigger go and does nothing else with its hands.
        for (id, _) in self.world.stores.knockdowns.iter() {
          if self.world.stores.weapons.holders.contains(id) {
            commands.insert(id, vec![WeaponCommand::Fire { is_down: false }]);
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
            difficulty: self.rules.difficulty,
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
          },
        );
        self.fire_weapon_callbacks(time.tick);
      }
    }

    Ok(())
  }

  /// Moves every mover as its intent asks, which it reads and never writes, in id order, the player's as a creature's;
  /// one whose requests ask a launch leaves the ground by it. One with stamina is weighed first by what its owner
  /// carries and wears and does what its stamina lets it, and what it exerted is told; one without is never tired. One
  /// without an intent asks no move and faces where it does.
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
    let floor: Option<GameNavFloor<'_>> = self.level.navigation_grid.as_ref().map(|grid| GameNavFloor { grid });

    for (id, mut mover) in movers.iter_mut(time.tick) {
      if let Some(launch) = launches.get(&id) {
        mover.launch(*launch);
      }

      if let Some(mut row) = stamina.get_mut(id, time.tick) {
        let values: AttributeValues<'_> = AttributeValues::new(&self.static_data.attributes, attributes.get(id));
        let load: StaminaLoad = Self::find_load(inventory, &*objects, id, values);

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
            ladders: &self.level.ladders,
            floor: floor.as_ref().map(|floor| floor as &dyn NavFloor),
            objects,
            time_factor,
            events: self.channels.movement_events.write(phase),
            exertion: &mut exertion,
          },
        )
      };

      // A mover standing still steps to where it stood.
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

  /// Where creature `id` faces: where its `intent` asks, or as its `body` or record stands with none.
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

  /// `id`'s view, its pitch first held so the eye's never passes vertical over `heading`, as a kick past the camera's
  /// limit is lost; none for a creature without one.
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

  /// How `mover` moves its `body` and aims as the weapons read it: walking at its speed along the ground, flying at
  /// none, crouched in either crouch, moving fast unless `intent` holds the slow-walk key or it leans, and aiming where
  /// the intent aims or else from the eye along its view, as `CActor::g_fireParams` aims a first-person shot.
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
