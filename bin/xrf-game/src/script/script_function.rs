use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use crate::script::before_hit_guards::BeforeHitGuard;
use crate::script::script_callbacks::{BinderUpdate, ScriptCallback};

/// A function a script module defines, by the shape the game calls it with, so binding it to a hook checks its shape
/// once at game start.
#[derive(Clone)]
pub enum ScriptFunction {
  BeforeHit(Arc<BeforeHitGuard>),
  Callback(Arc<ScriptCallback>),
  /// A binder class's update, bound to objects by the class's name.
  Binder(Arc<BinderUpdate>),
}

impl ScriptFunction {
  /// Returns the shape's name, for errors.
  pub fn get_shape(&self) -> &'static str {
    match self {
      Self::BeforeHit(_) => "before-hit guard",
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
