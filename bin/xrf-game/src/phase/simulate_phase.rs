use xrf_error::{XrfError, XrfResult};
use xrf_game_alife::{AlifeContext, AlifeEvent};
use xrf_game_animation::CreatureMotionsContext;
use xrf_game_body::CreatureBodiesContext;
use xrf_game_loop::{LoopSystem, LoopTime};
use xrf_game_navigation::{FormationContext, LocomotionContext, NavigationContext, PatrolContext};
use xrf_game_sound::{MaterialContact, MaterialSoundsContext, SoundCue};
use xrf_game_world::GameWorld;
use xrf_math::glam::Vec3;

use crate::hit::game_health_visuals::GameHealthVisuals;
use crate::phase::simulate_system::SimulateSystem;
use crate::state::game_event::GameEvent;
use crate::state::game_state::GameState;

impl GameState {
  /// Steps simulate `system` with the context built from its fields. Events go to `events`, A-Life's after its own
  /// hooks heard them.
  pub(crate) fn step_simulate(
    &mut self,
    system: SimulateSystem,
    time: &LoopTime,
    events: &mut Vec<GameEvent>,
  ) -> XrfResult<()> {
    match system {
      SimulateSystem::Sound => {
        xrf_profiler::scope!("sound");

        let contacts: Vec<MaterialContact> = events
          .iter()
          .filter_map(|event| match event {
            GameEvent::Movement(event) => Some(Self::get_contact(self.world.player, event)),
            GameEvent::Weapon(_)
            | GameEvent::Shot(_)
            | GameEvent::Bullet(_)
            | GameEvent::Damage(_)
            | GameEvent::Death(_)
            | GameEvent::Alife(_)
            | GameEvent::Sound(_) => None,
          })
          .collect();
        let mut cues: Vec<SoundCue> = Vec::new();

        self.material_sounds.step(
          time,
          MaterialSoundsContext {
            random: &mut self.world.random,
            contacts: &contacts,
            hooks: &self.hooks.sound,
            cues: &mut cues,
          },
        )?;
        events.extend(cues.into_iter().map(GameEvent::Sound));
      }
      SimulateSystem::Patrol => {
        xrf_profiler::scope!("patrol");

        self.patrol_routes.step(
          time,
          PatrolContext {
            seed: self.world.random.get_seed(),
            navigation: &mut self.navigation,
          },
        )?;
      }
      SimulateSystem::Formation => {
        xrf_profiler::scope!("formation");

        self.formation_slots.step(
          time,
          FormationContext {
            objects: &self.world.objects,
            navigation: &mut self.navigation,
          },
        )?;
      }
      SimulateSystem::Navigation => {
        xrf_profiler::scope!("navigation");

        self.navigation.step(
          time,
          NavigationContext {
            objects: &self.world.objects,
            locomotion: &mut self.locomotion,
          },
        )?;
      }
      SimulateSystem::Locomotion => {
        xrf_profiler::scope!("locomotion");

        self.locomotion.step(
          time,
          LocomotionContext {
            objects: &mut self.world.objects,
            navigation_grid: self.level.navigation_grid.as_ref(),
          },
        )?;
      }
      SimulateSystem::Physics => {
        xrf_profiler::scope!("physics step");

        self.level.physics.step(time.step.as_secs_f32())?;
      }
      SimulateSystem::Time => {
        xrf_profiler::scope!("game time");

        self.progress.time.step(time, ())?;
      }
      SimulateSystem::Alife => {
        xrf_profiler::scope!("alife");

        let GameWorld { objects, player, .. } = &mut self.world;
        let actor: Vec3 = objects
          .get_records()
          .get(*player)
          .ok_or_else(|| XrfError::new_internal_error(format!("the game holds no record of its player {player}")))?
          .position;
        let mut alife_events: Vec<AlifeEvent> = Vec::new();

        self.progress.alife.step(
          time,
          AlifeContext {
            objects,
            hooks: &self.hooks.alife,
            level: self.level.graph_level,
            actor,
            events: &mut alife_events,
          },
        )?;
        events.extend(alife_events.into_iter().map(GameEvent::Alife));
      }
      SimulateSystem::Animation => {
        xrf_profiler::scope!("animation");

        self.creature_motions.step(
          time,
          CreatureMotionsContext {
            objects: &self.world.objects,
            seed: self.world.random.get_seed(),
          },
        )?;
      }
      SimulateSystem::Body => {
        xrf_profiler::scope!("body");

        self.bodies.step(
          time,
          CreatureBodiesContext {
            objects: &self.world.objects,
            hit_boxes: &mut self.static_data.hit_boxes,
          },
        )?;

        if let Some(configs) = &self.static_data.configs {
          GameHealthVisuals { configs }.read_new((&self.bodies, time.tick), &mut self.static_data.health_visuals);
        }
      }
    }

    Ok(())
  }
}
