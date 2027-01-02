use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;
use xrf_game_script::{HandlerListing, HandlerStats};
use xrf_game_state::GameState;

use crate::read::game_read::GameRead;

/// Read of every handler that scripts define, in the order the game calls them. Calls none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GameHandlersRead;

impl GameHandlersRead {
  /// Describes `handler` on one line, with its latest failure.
  fn describe_handler(handler: &HandlerListing) -> String {
    let HandlerListing {
      event,
      stage,
      id,
      modules,
      subscribers,
      stats: HandlerStats {
        called,
        refused,
        failed,
        last_error,
      },
    } = handler;
    let subscribers: String = subscribers
      .map(|count| format!(", for {count} subscribed objects"))
      .unwrap_or_default();
    let error: String = last_error
      .as_ref()
      .map(|error| format!(": {error}"))
      .unwrap_or_default();

    let name: String = match id.get_name() {
      Some(name) => format!(": {name} of"),
      None => String::from(" in"),
    };

    format!(
      "{} {event}{name} {}{subscribers}, called {called}, refused {refused}, failed {failed}{error}",
      stage.get_name(),
      modules.join(", overridden by ")
    )
  }
}

impl GameRead for GameHandlersRead {
  type Report = Vec<HandlerListing>;

  fn read(self, stepper: &LoopStepper<GameState>) -> Vec<HandlerListing> {
    let state: &GameState = stepper.get_state();

    state
      .hooks
      .scripts
      .list_handlers(&state.handler_trace, &state.world.stores.scripts)
  }

  fn describe(report: Vec<HandlerListing>) -> ConsoleAnswer {
    if report.is_empty() {
      return ConsoleAnswer::succeed(vec![String::from("No script handles an event")]);
    }

    ConsoleAnswer::succeed(report.iter().map(Self::describe_handler).collect())
  }
}
