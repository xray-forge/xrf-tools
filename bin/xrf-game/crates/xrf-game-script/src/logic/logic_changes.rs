use xrf_game_objects::ObjectTransfer;
use xrf_game_volumes::VolumeEvent;

use crate::event::script_object_event::ScriptObjectEvent;

/// What changed in the game for the world's logic, beside the facts and states it reads itself.
#[derive(Clone, Copy, Debug, Default)]
pub struct LogicChanges<'t> {
  /// Items that changed holder since the logic last ran.
  pub transfers: &'t [ObjectTransfer],
  /// Creatures that entered or exited a volume this tick.
  pub volume_events: &'t [VolumeEvent],
  /// Events of the tick that rules and transitions wait for by name, in the order told. Those of the two above are
  /// among them.
  pub events: &'t [ScriptObjectEvent],
}
