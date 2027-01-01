use std::sync::Arc;

use xrf_game_movement::MovementEvent;
use xrf_game_script::{RefusedHit, ScriptEvent, ScriptObjectEvent};
use xrf_game_weapons::WeaponEventKind;

use crate::phase::game_channels::GameChannels;

/// Events of the tick as scripts and the world's rules hear them, read from the channels the systems filled.
impl GameChannels {
  /// Returns every event of the tick's movement, weapons and health, in the order handlers hear them.
  pub(crate) fn list_script_events(&self) -> impl Iterator<Item = ScriptObjectEvent> {
    self
      .list_movement_events()
      .chain(self.list_weapon_events())
      .chain(self.list_health_events())
  }

  /// Returns the jumps and landings of the tick.
  pub(crate) fn list_movement_events(&self) -> impl Iterator<Item = ScriptObjectEvent> {
    self.movement_events.get().iter().filter_map(|told| {
      let event: ScriptEvent = match &told.event {
        MovementEvent::Jump(_) => ScriptEvent::Jumped,
        MovementEvent::Landing(landing) => ScriptEvent::Landed { speed: landing.speed },
        MovementEvent::Step(_) => return None,
      };

      Some(ScriptObjectEvent {
        object: told.mover,
        event,
      })
    })
  }

  /// Returns each shot of the tick, with its jam after a shot that jammed.
  pub(crate) fn list_weapon_events(&self) -> impl Iterator<Item = ScriptObjectEvent> {
    self.weapon_events.get().iter().flat_map(|told| {
      let events: [Option<ScriptEvent>; 2] = match told.kind {
        WeaponEventKind::Shot {
          is_misfired, rounds, ..
        } => [
          Some(ScriptEvent::WeaponFired {
            weapon: told.weapon,
            rounds,
          }),
          is_misfired.then_some(ScriptEvent::WeaponJammed { weapon: told.weapon }),
        ],
        _ => [None, None],
      };

      events.into_iter().flatten().map(|event| ScriptObjectEvent {
        object: told.owner,
        event,
      })
    })
  }

  /// Returns the tick's refused hits, then the hit behind each of its damages, then each of its deaths.
  pub(crate) fn list_health_events(&self) -> impl Iterator<Item = ScriptObjectEvent> {
    let refused = self
      .refused_hits
      .get()
      .iter()
      .map(|RefusedHit { hit, handler }| ScriptObjectEvent {
        object: hit.target,
        event: ScriptEvent::HitRefused {
          amount: hit.power,
          who: hit.owner,
          bone: hit.bone.clone(),
          handler: Arc::clone(handler),
        },
      });
    let hits = self.damages.get().iter().map(|damage| ScriptObjectEvent {
      object: damage.hit.target,
      event: ScriptEvent::Hit {
        amount: damage.hit.power,
        who: damage.hit.owner,
        bone: damage.hit.bone.clone(),
      },
    });
    let deaths = self.deaths.get().iter().map(|death| ScriptObjectEvent {
      object: death.creature,
      event: ScriptEvent::Death { killer: death.killer },
    });

    refused.chain(hits).chain(deaths)
  }
}
