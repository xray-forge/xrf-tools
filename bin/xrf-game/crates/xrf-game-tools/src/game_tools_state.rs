use crate::devtools::game_panels::GamePanels;
use crate::memory::game_memory_watch::GameMemoryWatch;

/// The tools' own state: the open panels (tools mode, drawings, the debug view, the inspected object) and the process's
/// memory as last read. The tools' parts share it on the main thread (`Rc<RefCell<..>>`), each borrowing it for one
/// step and never across a console line: the tools' console lends the panels to each line, the overlay's half reads
/// and changes both, and the control endpoint and the screenshot writer read them into where the game stands.
#[derive(Debug, Default)]
pub(crate) struct GameToolsState {
  pub(crate) panels: GamePanels,
  pub(crate) memory: GameMemoryWatch,
}
