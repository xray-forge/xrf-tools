use xrf_game_script::{ScriptEvent, ScriptObjectEvent};
use xrf_game_weapons::WeaponEventKind;

use crate::phase::game_channels::GameChannels;

/// Events of the tick as scripts and the world's rules hear them, read from the channels the systems filled.
impl GameChannels {
  /// Returns every event of the tick's weapons and health, in the order callbacks hear them.
  pub(crate) fn list_script_events(&self) -> impl Iterator<Item = ScriptObjectEvent> {
    self.list_weapon_events().chain(self.list_health_events())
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

  /// Returns the hit behind each of the tick's damages, then each of its deaths.
  pub(crate) fn list_health_events(&self) -> impl Iterator<Item = ScriptObjectEvent> {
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

    hits.chain(deaths)
  }
}
