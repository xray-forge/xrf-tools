use std::sync::Arc;

use xrf_game_movement::MovementEvent;
use xrf_game_objects::ObjectId;
use xrf_game_script::{RefusedHit, ScriptEvent};
use xrf_game_weapons::WeaponEventKind;

use crate::phase::game_channels::GameChannels;

/// Events of the tick as scripts and the world's rules hear them, read from the channels the systems filled.
impl GameChannels {
  /// Returns every event of the tick's movement, weapons and health, in the order handlers hear them.
  pub(crate) fn list_script_events(&self) -> impl Iterator<Item = ScriptEvent> {
    self
      .list_movement_events()
      .chain(self.list_weapon_events())
      .chain(self.list_health_events())
  }

  /// Returns the jumps and landings of the tick.
  pub(crate) fn list_movement_events(&self) -> impl Iterator<Item = ScriptEvent> {
    self.movement_events.get().iter().filter_map(|told| {
      let subject: ObjectId = told.mover;

      match &told.event {
        MovementEvent::Jump(_) => Some(ScriptEvent::Jumped { subject }),
        MovementEvent::Landing(landing) => Some(ScriptEvent::Landed {
          subject,
          speed: landing.speed,
        }),
        MovementEvent::Step(_) => None,
      }
    })
  }

  /// Returns each shot of the tick, with its jam after a shot that jammed.
  pub(crate) fn list_weapon_events(&self) -> impl Iterator<Item = ScriptEvent> {
    self.weapon_events.get().iter().flat_map(|told| {
      let (subject, weapon): (ObjectId, ObjectId) = (told.owner, told.weapon);
      let events: [Option<ScriptEvent>; 2] = match told.kind {
        WeaponEventKind::Shot {
          is_misfired, rounds, ..
        } => [
          Some(ScriptEvent::WeaponFired {
            subject,
            weapon,
            rounds,
          }),
          is_misfired.then_some(ScriptEvent::WeaponJammed { subject, weapon }),
        ],
        _ => [None, None],
      };

      events.into_iter().flatten()
    })
  }

  /// Returns the tick's refused hits, then the hit behind each of its damages, then each of its deaths.
  pub(crate) fn list_health_events(&self) -> impl Iterator<Item = ScriptEvent> {
    let refused = self
      .refused_hits
      .get()
      .iter()
      .map(|RefusedHit { hit, handler }| ScriptEvent::HitRefused {
        subject: hit.target,
        attacker: hit.owner,
        amount: hit.power,
        bone: hit.bone.clone(),
        handler: Arc::clone(handler),
      });
    let hits = self.damages.get().iter().map(|damage| ScriptEvent::Hit {
      subject: damage.hit.target,
      attacker: damage.hit.owner,
      amount: damage.hit.power,
      bone: damage.hit.bone.clone(),
    });
    let deaths = self.deaths.get().iter().map(|death| ScriptEvent::Death {
      subject: death.creature,
      killer: death.killer,
    });

    refused.chain(hits).chain(deaths)
  }
}
