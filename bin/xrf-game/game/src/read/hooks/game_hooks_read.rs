use xrf_game_console::ConsoleAnswer;
use xrf_game_hooks::HookListing;
use xrf_game_loop::LoopStepper;

use crate::read::game_read::GameRead;
use crate::state::game_state::GameState;

/// The hooks read: every hook point the game's registry holds, in name order, with its kind and whether it still holds
/// its system's default. It copies names and flags and calls no entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GameHooksRead;

impl GameRead for GameHooksRead {
  type Report = Vec<HookListing>;

  fn read(self, stepper: &LoopStepper<GameState>) -> Vec<HookListing> {
    stepper.get_state().hooks.list()
  }

  /// A point a line, its name, kind and whether it holds its default or was replaced, each in a column as wide as its
  /// widest.
  fn describe(report: Vec<HookListing>) -> ConsoleAnswer {
    if report.is_empty() {
      return ConsoleAnswer::succeed(vec![String::from("No hook point is registered")]);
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
