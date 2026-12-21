use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use xrf_collections::BTreeMap;

use crate::script::script_callbacks::ScriptCallback;
use crate::script::script_function::ScriptFunction;

/// What the game's scripts define, as the script engine's global table holds it: functions by global name, and the
/// global callbacks registered by callback name (`callback` table names). The game resolves it once at start; Rust
/// closures stand in for script functions until a script runtime loads them.
#[derive(Clone, Default)]
pub struct ScriptModule {
  functions: BTreeMap<String, ScriptFunction>,
  callbacks: Vec<(String, Arc<ScriptCallback>)>,
}

impl ScriptModule {
  /// Defines global `name` as `function`, returning what it replaced.
  pub fn set_function(&mut self, name: &str, function: ScriptFunction) -> Option<ScriptFunction> {
    self.functions.insert(String::from(name), function)
  }

  /// Registers `callback` for every object's events of the kind named `kind`, after those registered before.
  pub fn add_callback(&mut self, kind: &str, callback: Arc<ScriptCallback>) {
    self.callbacks.push((String::from(kind), callback));
  }

  /// Returns every global function with its name, in name order.
  pub(crate) fn get_functions(&self) -> &BTreeMap<String, ScriptFunction> {
    &self.functions
  }

  /// Returns every global callback with its kind's name, in registration order.
  pub(crate) fn get_callbacks(&self) -> &[(String, Arc<ScriptCallback>)] {
    &self.callbacks
  }
}

impl Debug for ScriptModule {
  /// Formats the functions' names and shapes and the callbacks' kinds, without the functions.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("ScriptModule")
      .field("functions", &self.functions)
      .field(
        "callbacks",
        &self.callbacks.iter().map(|(kind, _)| kind).collect::<Vec<&String>>(),
      )
      .finish()
  }
}
