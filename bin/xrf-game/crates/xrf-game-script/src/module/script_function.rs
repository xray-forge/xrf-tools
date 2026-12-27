use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use crate::binder::binder_update::BinderUpdate;
use crate::callback::script_callbacks::ScriptCallback;
use crate::hooks::before_hit_guards::BeforeHitGuard;
use crate::hooks::movement_listeners::MovementListener;

/// Function defined by a script module, by the shape the game calls it with; binding it to a hook checks the shape once
/// at game start.
#[derive(Clone)]
pub enum ScriptFunction {
  BeforeHit(Arc<BeforeHitGuard>),
  /// Listener of the actor's jumps and landings.
  Movement(Arc<MovementListener>),
  Callback(Arc<ScriptCallback>),
  /// Update of a binder class, bound to objects by the class name.
  Binder(Arc<BinderUpdate>),
}

impl ScriptFunction {
  /// Returns the name of the shape, for errors.
  pub(crate) fn get_shape(&self) -> &'static str {
    match self {
      Self::BeforeHit(_) => "before-hit guard",
      Self::Movement(_) => "movement listener",
      Self::Callback(_) => "callback",
      Self::Binder(_) => "binder",
    }
  }
}

impl Debug for ScriptFunction {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter.write_str(self.get_shape())
  }
}
