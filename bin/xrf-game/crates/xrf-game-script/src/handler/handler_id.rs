use std::fmt::{self, Display, Formatter};
use std::sync::Arc;

use crate::handler::handler_stage::HandlerStage;

/// What tells a handler from every other.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum HandlerId {
  Name(Arc<str>),
  /// One without a name: the only one that the module has for the event and the stage.
  Unnamed {
    module: Arc<str>,
    event: Arc<str>,
    stage: HandlerStage,
  },
}

impl HandlerId {
  /// Returns its name, if it has one.
  pub fn get_name(&self) -> Option<&str> {
    match self {
      Self::Name(name) => Some(name),
      Self::Unnamed { .. } => None,
    }
  }
}

impl Display for HandlerId {
  /// Writes it as the log and the console name it: `count_losses`, or `death in camp` without a name.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    match self {
      Self::Name(name) => formatter.write_str(name),
      Self::Unnamed {
        module,
        event,
        stage: HandlerStage::Before,
      } => write!(formatter, "before {event} in {module}"),
      Self::Unnamed { module, event, .. } => write!(formatter, "{event} in {module}"),
    }
  }
}
