use crate::devtools::game_panels::GamePanels;
use crate::memory::game_memory_watch::GameMemoryWatch;

/// State the tools' parts share on the main thread: the open panels and the last process memory read.
///
/// Each part borrows it for one step, never across a console line, because the console borrows it to run the line.
#[derive(Debug, Default)]
pub(crate) struct GameToolsState {
  pub(crate) panels: GamePanels,
  pub(crate) memory: GameMemoryWatch,
}
