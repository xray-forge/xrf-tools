use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use xrf_collections::BTreeMap;

use crate::callback::script_callbacks::ScriptCallback;
use crate::module::script_function::ScriptFunction;

/// Definitions of the game's scripts: functions by global name, and global callbacks by the name of their event.
///
/// The game resolves the module once at start. The functions are Rust closures until a script runtime loads scripts.
#[derive(Clone, Default)]
pub struct ScriptModule {
  functions: BTreeMap<String, ScriptFunction>,
  callbacks: Vec<(String, Arc<ScriptCallback>)>,
}

impl ScriptModule {
  /// Defines global `name` as `function` and returns the function it replaced.
  pub fn set_function(&mut self, name: &str, function: ScriptFunction) -> Option<ScriptFunction> {
    self.functions.insert(String::from(name), function)
  }

  /// Registers `callback` for the event named `event` on every object, after earlier ones.
  pub fn add_callback(&mut self, event: &str, callback: Arc<ScriptCallback>) {
    self.callbacks.push((String::from(event), callback));
  }

  /// Returns every global function by name.
  pub(crate) fn get_functions(&self) -> &BTreeMap<String, ScriptFunction> {
    &self.functions
  }

  /// Returns every global callback with the name of its event, in registration order.
  pub(crate) fn get_callbacks(&self) -> &[(String, Arc<ScriptCallback>)] {
    &self.callbacks
  }
}

impl Debug for ScriptModule {
  /// Formats the names and shapes of the functions and the events of the callbacks.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("ScriptModule")
      .field("functions", &self.functions)
      .field(
        "callbacks",
        &self.callbacks.iter().map(|(event, _)| event).collect::<Vec<&String>>(),
      )
      .finish()
  }
}
