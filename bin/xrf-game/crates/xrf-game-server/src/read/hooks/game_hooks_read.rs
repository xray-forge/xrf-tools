use xrf_game_console::ConsoleAnswer;
use xrf_game_hooks::HookListing;
use xrf_game_loop::LoopStepper;
use xrf_game_state::GameState;

use crate::read::game_read::GameRead;

/// Read of every hook point, by name, with its kind and whether it holds the default. Calls no hook.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GameHooksRead;

impl GameRead for GameHooksRead {
  type Report = Vec<HookListing>;

  fn read(self, stepper: &LoopStepper<GameState>) -> Vec<HookListing> {
    stepper.get_state().hooks.list()
  }

  /// Describes one hook per line, in aligned columns: name, kind, and default or replaced.
  fn describe(report: Vec<HookListing>) -> ConsoleAnswer {
    if report.is_empty() {
      return ConsoleAnswer::succeed(vec![String::from("No hook is resolved")]);
    }

    let names: usize = report
      .iter()
      .map(|listing| listing.name.len())
      .max()
      .unwrap_or_default();
    let kinds: usize = report
      .iter()
      .map(|listing| listing.kind.get_name().len())
      .max()
      .unwrap_or_default();

    ConsoleAnswer::succeed(
      report
        .iter()
        .map(|listing| {
          format!(
            "{:names$}  {:kinds$}  {}",
            listing.name,
            listing.kind.get_name(),
            if listing.is_default { "default" } else { "replaced" }
          )
        })
        .collect(),
    )
  }
}
