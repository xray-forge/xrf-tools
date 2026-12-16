use xrf_collections::OrderedMap;
use xrf_error::XrfResult;
use xrf_game_attributes::AttributeValues;
use xrf_game_collision::ObstaclesContext;
use xrf_game_contract::{
  CreatureIntent, MovementAction, MovementCapabilities, MovementHeading, MovementInputState, ShotAim, StaminaExertion,
  ViewState, WeaponCommand,
};
use xrf_game_inventory::{Inventory, InventoryMut};
use xrf_game_loop::LoopTime;
use xrf_game_movement::{Movement, MovementContext, MovementMode, Mover, WalkStance, WalkState};
use xrf_game_objects::ObjectId;
use xrf_game_vitals::StaminaLoad;
use xrf_game_weapons::{WeaponShooter, Weapons, WeaponsContext};
use xrf_game_world::{GameWorld, Online, RowMut, Store};
use xrf_math::glam::Vec3;

use crate::phase::act_system::ActSystem;
use crate::state::game_holder_inventory::GameHolderInventory;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

/// The act phase as the writer of its channels: only its step holds one, so no other phase writes them.
#[derive(Debug)]
pub(crate) struct ActPhase {
  _private: (),
}

impl GameState {
  /// Steps act `system`: each creature's use key acts on what it looks at; online props and creatures stand as
  /// obstacles where the registry puts them; each mover moves as its intent asks, the eye facing its heading turned by
  /// its view, telling its steps and what it exerted, and the actor's jumps and landings go to their listeners; or
  /// every holder's firearm takes the aim its intent gives and the commands its requests give and fires, its events,
  /// shots and sounds handed on and its holder's fired and jammed callbacks fired.
  pub(crate) fn step_act(&mut self, system: ActSystem, time: &LoopTime) -> XrfResult<()> {
    let phase: ActPhase = ActPhase { _private: () };

    match system {
      ActSystem::Interact => self.step_interact(&phase, time.tick),
      ActSystem::Obstacles => self.level.obstacles.sync(ObstaclesContext {
        objects: &self.world.objects,
        player: self.world.player,
        shells: self.caches.shells_mut(),
        creatures: &self.static_data.creature_shapes,
        physics: &mut self.level.physics,
      }),
      ActSystem::Movement => {
        self.step_movers(time, &phase)?;
        self.tell_movement(time.tick);
      }
      ActSystem::Weapons => {
        // Taken from every creature asked, a holder or not, so none waits for hands its creature lacks.
        let commands: OrderedMap<ObjectId, Vec<WeaponCommand>> = self.world.stores.take_requests(time.tick, |row| {
          (!row.weapon.is_empty()).then(|| std::mem::take(&mut row.weapon))
        });
        let GameWorld {
          objects,
          player,
          random,
          stores:
            GameStores {
              intents,
              movers,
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
          let shooter: WeaponShooter = match movers.get(id) {
            Some(mover) => Self::find_shooter(mover, intent),
            None => intent.aim.map_or(holder.shooter, |aim| WeaponShooter {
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

  /// Moves every mover as its intent asks, which it reads and never writes, weighing first what its owner carries and
  /// wears, then handing movement what its stamina lets it do: one without an intent holds no key and faces where its
  /// eye does, one without stamina is never tired.
  fn step_movers(&mut self, time: &LoopTime, phase: &ActPhase) -> XrfResult<()> {
    let GameWorld {
      objects,
      stores:
        GameStores {
          intents,
          movers,
          stamina,
          inventory,
          views,
          attributes,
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

    for (id, mut mover) in movers.iter_mut(time.tick) {
      let values: AttributeValues<'_> = AttributeValues::new(&self.static_data.attributes, attributes.get(id));
      let load: StaminaLoad = Self::find_load((inventory, &*objects), (id, values));

      if let Some(mut row) = stamina.get_mut(id, time.tick)
        && *row.get_load() != load
      {
        row.set_load(load, &self.static_data.stamina);
      }

      let capabilities: MovementCapabilities = stamina
        .get(id)
        .map_or_else(MovementCapabilities::default, MovementCapabilities::from);
      let (input, heading): (MovementInputState, MovementHeading) = intents.get(id).map_or(
        (MovementInputState::default(), mover.get_camera().get_heading()),
        |intent| (intent.input, intent.heading),
      );
      let look: ViewState = Self::hold_look(views, (id, heading), time.tick);
      let mut exertion: StaminaExertion = StaminaExertion::of_creature(id);

      // A mover standing still steps to where it stood.
      mover.update_if_changed(|mover: &mut Mover| {
        Movement::step(
          time,
          MovementContext {
            config: &self.static_data.movement,
            id,
            mover,
            input: &input,
            heading: heading.turned(look.yaw, look.pitch),
            capabilities,
            physics: &mut self.level.physics,
            ladders: &self.level.ladders,
            objects,
            time_factor,
            events: self.channels.movement_events.write(phase),
            exertion: &mut exertion,
          },
        )
      })?;

      self.channels.exertions.write(phase).push(exertion);
    }

    Ok(())
  }

  /// `id`'s view, its pitch first held so the eye's never passes vertical over `heading`, as a kick past the camera's
  /// limit is lost; none for a creature without one.
  fn hold_look(
    views: &mut Store<ViewState, Online>,
    (id, heading): (ObjectId, MovementHeading),
    tick: u64,
  ) -> ViewState {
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

  /// How `mover` moves and aims as the weapons read it: walking at its speed along the ground, flying at none,
  /// crouched in either crouch, moving fast unless `intent` holds the slow-walk key or it leans, and aiming where the
  /// intent aims or else from the eye along its view, as `CActor::g_fireParams` aims a first-person shot.
  pub(crate) fn find_shooter(mover: &Mover, intent: &CreatureIntent) -> WeaponShooter {
    let walk: &WalkState = mover.get_walk();
    let is_walking: bool = mover.get_mode() == MovementMode::Walk;

    WeaponShooter {
      speed: if is_walking { walk.ground_velocity.length() } else { 0.0 },
      aim: intent.aim.unwrap_or_else(|| ShotAim {
        origin: mover.get_camera().position,
        direction: mover.get_camera().get_forward().normalize_or(Vec3::Z),
      }),
      is_crouched: is_walking && walk.stance != WalkStance::Standing,
      is_accelerated: !intent.input.is_held(MovementAction::Accel) && walk.lean.is_none(),
    }
  }
}
