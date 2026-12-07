use xrf_error::XrfResult;
use xrf_game_combat::ViewState;
use xrf_game_loop::{LoopSystem, LoopTime};
use xrf_game_movement::{MovementContext, MovementEvent, MovementHeading};
use xrf_game_weapons::{WeaponShooter, Weapons, WeaponsContext};
use xrf_game_world::{GameWorld, RowMut};

use crate::phase::act_system::ActSystem;
use crate::state::game_event::GameEvent;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

/// The act phase as the writer of its channels: only its step holds one, so no other phase writes them.
#[derive(Debug)]
pub struct ActPhase {
  _private: (),
}

impl GameState {
  /// Steps act `system`: the player moves, the eye facing its heading turned by its view, or every holder's firearm
  /// takes what its controller asked and fires, its events, shots and sounds handed on and its holder's fired and
  /// jammed callbacks fired.
  pub(crate) fn step_act(&mut self, system: ActSystem, time: &LoopTime, events: &mut Vec<GameEvent>) -> XrfResult<()> {
    let phase: ActPhase = ActPhase { _private: () };

    match system {
      ActSystem::Movement => {
        xrf_profiler::scope!("movement");

        let mut movement_events: Vec<MovementEvent> = Vec::new();
        let look: ViewState = self.hold_look(time.tick);

        self.stamina.set_load(self.get_player_load());
        self.movement.step(
          time,
          MovementContext {
            physics: &mut self.level.physics,
            ladders: &self.level.ladders,
            objects: &mut self.world.objects,
            player: self.world.player,
            look: MovementHeading {
              yaw: look.yaw,
              pitch: look.pitch,
            },
            stamina: &mut self.stamina,
            time_factor: self.progress.time.get_clock().factor,
            hooks: &self.hooks.movement,
            events: &mut movement_events,
          },
        )?;
        events.extend(movement_events.into_iter().map(GameEvent::Movement));
      }
      ActSystem::Weapons => {
        xrf_profiler::scope!("weapons");

        let shooter: WeaponShooter = self.get_shooter();
        let GameWorld {
          objects,
          player,
          random,
          stores: GameStores { weapons, views, .. },
        } = &mut self.world;

        if let Some(mut holder) = weapons.holders.get_mut(*player, time.tick) {
          holder.shooter = shooter;
        }

        for intent in self.channels.intents.get() {
          if let Some(mut holder) = weapons.holders.get_mut(intent.holder, time.tick) {
            holder.take_intent(intent);
          }
        }

        Weapons::step(
          time,
          WeaponsContext {
            configs: &self.static_data.weapons,
            stores: weapons,
            views,
            objects,
            random,
            inventory: &mut self.inventory,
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

  /// The player's view, its pitch first held so the eye's never passes vertical over the presented heading, as a kick
  /// past the camera's limit is lost; none for a player without one.
  fn hold_look(&mut self, tick: u64) -> ViewState {
    let heading: MovementHeading = self.movement.get_heading();
    let Some(mut view): Option<RowMut<'_, ViewState>> = self.world.stores.views.get_mut(self.world.player, tick) else {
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
}
