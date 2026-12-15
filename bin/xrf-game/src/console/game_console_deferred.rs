use std::any::Any;
use std::fmt::Debug;

use crate::layer::game_layer_context::GameLayerContext;

/// Work a console line leaves to play, applied to the layer context once the line ran, in order with the other
/// effects. A tool's line asks its own work through it, and so does a screenshot, so the console's effects name no
/// tool; a test takes the asked value back by its type, as a `Box<dyn Any>`.
pub(crate) trait GameConsoleDeferred: Any + Debug {
  /// Does the work against `context`.
  fn apply(self: Box<Self>, context: &mut GameLayerContext<'_>);
}
