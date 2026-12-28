/// Step of a windowed run's shutdown, in order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GameShutdownStep {
  /// Takes the game off the screen.
  Screen,
  /// Saves the changed settings.
  Settings,
  /// Finishes the save being written and stops the game's loop.
  Game,
  /// Stops the renderer and closes the window.
  Renderer,
}
